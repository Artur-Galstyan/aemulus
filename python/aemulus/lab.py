import asyncio
import socket
import sys
import threading
import time
from collections.abc import AsyncIterator
from dataclasses import replace
from importlib.resources import files
from pathlib import Path
from typing import Literal
from urllib.parse import urlsplit

import mujoco.viewer
import numpy as np
import yaml
from connectrpc.code import Code
from connectrpc.errors import ConnectError
from hypercorn import Config
from hypercorn.asyncio import serve
from jaxtyping import Float
from mujoco import (
    MjData,
    MjModel,
    MjSpec,
    mj_forward,
    mj_getState,
    mj_resetData,
    mj_setState,
    mj_stateSize,
    mj_step,
    mjtState,
)

from aemulus.device import Device, PredefinedDevice
from aemulus.labware import Labware
from aemulus.models import MODELS
from aemulus.sim.v1.sim_connect import SimService, SimServiceASGIApplication
from aemulus.sim.v1.sim_pb import (
    Collision,
    GetEqualityRequest,
    GetEqualityResponse,
    GetJointRequest,
    GetJointResponse,
    GetModelRequest,
    GetModelResponse,
    GetSensorRequest,
    GetSensorResponse,
    GetTimeRequest,
    GetTimeResponse,
    ListDevicesRequest,
    ListDevicesResponse,
    ResetRequest,
    ResetResponse,
    SetActuatorRequest,
    SetActuatorResponse,
    SetSpeedRequest,
    SetSpeedResponse,
    StreamStateRequest,
    StreamStateResponse,
)
from aemulus.sim.v1.sim_pb import (
    Device as DeviceProto,
)


def _collect_meshes(child: MjSpec, prefix: str, meshes: dict[str, bytes]) -> None:
    for mesh in child.meshes:
        file = f"{prefix}_{mesh.file}"
        meshes[file] = (
            Path(child.modelfiledir) / child.meshdir / mesh.file
        ).read_bytes()
        mesh.file = file


def check_overlap(model: MjModel, data: MjData) -> None:
    Box = tuple[str, Float[np.ndarray, "3"], Float[np.ndarray, "3"]]
    mj_forward(model, data)

    def geom_box(model: MjModel, data: MjData, g: int) -> tuple[np.ndarray, np.ndarray]:
        rot = data.geom_xmat[g].reshape(3, 3)
        center = data.geom_xpos[g] + rot @ model.geom_aabb[g, :3]
        half = np.abs(rot) @ model.geom_aabb[g, 3:]
        return center - half, center + half

    def boxes_overlap(a: Box, b: Box) -> bool:
        _, a_lo, a_hi = a
        _, b_lo, b_hi = b

        a_lo_x, a_lo_y, a_lo_z = a_lo
        a_hi_x, a_hi_y, a_hi_z = a_hi
        b_lo_x, b_lo_y, b_lo_z = b_lo
        b_hi_x, b_hi_y, b_hi_z = b_hi

        def _axis_overlaps(a_lo, a_hi, b_lo, b_hi) -> bool:
            return a_lo < b_hi - 1e-3 and b_lo < a_hi - 1e-3

        return (
            _axis_overlaps(a_lo_x, a_hi_x, b_lo_x, b_hi_x)
            and _axis_overlaps(a_lo_y, a_hi_y, b_lo_y, b_hi_y)
            and _axis_overlaps(a_lo_z, a_hi_z, b_lo_z, b_hi_z)
        )

    def find_overlap(boxes: list[Box]) -> bool:
        for i, a in enumerate(boxes):
            for b in boxes[i + 1 :]:
                if a[0] != b[0] and boxes_overlap(a, b):
                    return True
        return False

    geoms = [geom_box(model, data, g) for g in range(model.ngeom)]
    boxes = []
    for g, (lo, hi) in enumerate(geoms):
        body = model.body(model.geom_bodyid[g]).name
        if "/" in body and (model.geom_contype[g] or model.geom_conaffinity[g]):
            boxes.append((body.split("/")[0], lo, hi))
    if find_overlap(boxes):
        raise ValueError("geoms overlap")


def check_contact(
    model: MjModel,
    data: MjData,
    labware_owners: dict[str, str],
    tools_by_owner: dict[str, frozenset[str]],
) -> Collision | None:
    Kind = Literal["labware", "static", "moving", "tool"]
    Contact = tuple[tuple[str, Kind, str], tuple[str, Kind, str], np.ndarray]

    def part(model: MjModel, g: int) -> tuple[str, Kind, str]:
        body = model.body(model.geom_bodyid[g]).name
        body_id = model.geom_bodyid[g]
        owner, _, local = body.partition("/")
        if owner in labware_owners:
            kind = "labware"
        elif local in tools_by_owner.get(owner, frozenset()):
            kind = "tool"
        elif not local or model.body_weldid[body_id] == 0:
            kind = "static"
        else:
            kind = "moving"

        return (owner, kind, model.geom(g).name)

    def find_collision(contacts: list[Contact]) -> Contact | None:
        for a, b, pos in contacts:
            a_owner, a_kind, _ = a
            b_owner, b_kind, _ = b

            if a_owner == b_owner:
                continue
            if a_kind == "labware" and b_kind in ["labware", "static", "tool"]:
                continue
            if b_kind == "labware" and a_kind in ["labware", "static", "tool"]:
                continue

            return (a, b, pos)

        return None

    contacts = [
        (part(model, g1), part(model, g2), data.contact.pos[i])
        for i, (g1, g2) in enumerate(
            zip(data.contact.geom1.tolist(), data.contact.geom2.tolist())
        )
    ]

    collision = find_collision(contacts)
    if collision is not None:
        a, b, pos = collision
        return Collision(geom1=a[2], geom2=b[2], pos=pos.tolist())
    return None


def load_lab(lab_file_path: Path) -> Lab:
    with open(lab_file_path, "r") as f:
        lab = yaml.safe_load(f)

    devices: list[Device] = []
    for d in lab.get("devices", []):
        if "model" in d:
            device = MODELS[d.pop("model")](**d)
        else:
            device = Device(**d | {"mjcf": str(lab_file_path.parent / d["mjcf"])})
        devices.append(device)

    labware = [
        replace(Labware(**l), mjcf=str(lab_file_path.parent / l["mjcf"]))
        for l in lab.get("labware", [])
    ] or None
    return create_lab(devices, labware, lab.get("sim_url", None))


def create_lab(
    devices: list[Device],
    labware: list[Labware] | None = None,
    sim_url: str | None = None,
) -> Lab:
    for device in devices:
        if device.address is None and isinstance(device, PredefinedDevice):
            if sim_url is None:
                raise ValueError("sim_url is None, but device is a PredefinedDevice")
            device.start_sim_server(sim_url)

    lab = Lab(devices, labware)
    if labware or any(device.address is None for device in devices):
        if sim_url is None:
            raise ValueError("sim_url is None, but trying to run a simulation")
        lab.sim = SimServer(lab)
        run_sim(lab.sim, sim_url)
    return lab


class Lab:
    devices: list[Device]
    model: MjModel
    sim: SimServer | None
    meshes: dict[str, bytes]
    labware_bodies: dict[str, str]
    tools_by_owner: dict[str, frozenset[str]]

    def __init__(self, devices: list[Device], labware: list[Labware] | None = None):
        self.devices = devices
        self.sim = None
        self.labware_bodies = {}
        self.meshes = {}
        spec = MjSpec.from_file(str(files("aemulus") / "assets/lab.xml"))
        for device in self.devices:
            if device.address is None:
                if device.pos is None:
                    raise ValueError(f"Device {device.device_name} has no position")
                child = MjSpec.from_file(device.mjcf)
                frame = spec.worldbody.add_frame(pos=device.pos)
                prefix = f"{device.device_name}/"
                _collect_meshes(child, device.device_name, self.meshes)
                spec.attach(child, prefix=prefix, frame=frame)

        for item in labware or []:
            child = MjSpec.from_file(item.mjcf)
            root_body = child.worldbody.bodies[0]
            root_name = root_body.name
            if item.free:
                root_body.add_freejoint()
            frame = spec.worldbody.add_frame(pos=item.pos)
            prefix = f"{item.name}/"
            _collect_meshes(child, item.name, self.meshes)
            spec.attach(child, prefix=prefix, frame=frame)
            self.labware_bodies[item.name] = f"{item.name}/{root_name}"

        spec.assets = {**self.meshes}
        self.model = spec.compile()
        self.xml = spec.to_xml()
        self.tools_by_owner = {
            t.name.removesuffix("/tools"): frozenset(t.data.split())
            for t in spec.texts
            if t.name.endswith("/tools")
        }

    def labware_pos(self, name: str) -> Float[np.ndarray, "3"]:
        if self.sim is None:
            raise ValueError("no simulation")
        data = MjData(self.model)
        mj_setState(self.model, data, self.sim.state, mjtState.mjSTATE_INTEGRATION)
        mj_forward(self.model, data)
        return data.body(self.labware_bodies[name]).xpos.copy()

    def keep_alive(self):
        try:
            while True:
                time.sleep(0.1)
        except KeyboardInterrupt:
            pass

    def view(self) -> None:
        if self.sim is None:
            raise ValueError("no simulation to view")
        sim = self.sim

        def _loop():
            data = MjData(self.model)
            spec = mjtState.mjSTATE_INTEGRATION
            with mujoco.viewer.launch_passive(self.model, data) as viewer:
                while viewer.is_running():
                    with viewer.lock():
                        mj_setState(self.model, data, sim.state, spec)
                        mj_forward(self.model, data)
                    viewer.sync()
                    time.sleep(1 / 60)

        threading.Thread(target=_loop, daemon=True).start()


class SimServer(SimService):
    data: MjData
    state: Float[np.ndarray, "nstate"]
    ctrl: Float[np.ndarray, "nu"]
    lab: Lab

    collision: Collision | None
    speed: float

    def __init__(self, lab: Lab):
        self.lab = lab
        self.devices = [device for device in lab.devices if device.address is None]
        self.data = MjData(self.lab.model)
        self.state = self.reset_sim()
        joints = self.lab.model.actuator_trnid[:, 0]
        self.ctrl = self.state[1 + self.lab.model.jnt_qposadr[joints]]
        self.collision = None
        self.speed = 1.0
        check_overlap(self.lab.model, self.data)

    def reset_sim(self) -> Float[np.ndarray, "nstate"]:
        spec = mjtState.mjSTATE_INTEGRATION
        mj_resetData(self.lab.model, self.data)
        state = np.empty(mj_stateSize(self.lab.model, spec))
        mj_getState(self.lab.model, self.data, state, spec)
        return state

    def step(self) -> None:
        if self.collision is not None:
            return
        mj_setState(self.lab.model, self.data, self.state, mjtState.mjSTATE_INTEGRATION)
        self.data.ctrl[:] = self.ctrl
        mj_step(self.lab.model, self.data)
        for device in self.devices:
            device.on_step(self.lab.model, self.data)
        next_state = np.empty_like(self.state)
        mj_getState(self.lab.model, self.data, next_state, mjtState.mjSTATE_INTEGRATION)

        self.collision = check_contact(
            self.lab.model, self.data, self.lab.labware_bodies, self.lab.tools_by_owner
        )

        self.state = next_state

    async def get_joint(self, request: GetJointRequest, ctx, /) -> GetJointResponse:
        self._raise_on_collision()
        joint = self.lab.model.joint(request.joint)
        position = self.state[1 + joint.qposadr[0]]
        velocity = self.state[1 + self.lab.model.nq + joint.dofadr[0]]
        return GetJointResponse(position=position, velocity=velocity)

    async def set_actuator(
        self, request: SetActuatorRequest, ctx, /
    ) -> SetActuatorResponse:
        self._raise_on_collision()
        self.ctrl[self.lab.model.actuator(request.actuator).id] = request.value
        return SetActuatorResponse()

    async def get_model(self, _request: GetModelRequest, ctx, /) -> GetModelResponse:
        return GetModelResponse(xml=self.lab.xml, meshes=self.lab.meshes)

    async def stream_state(
        self, request: StreamStateRequest, ctx, /
    ) -> AsyncIterator[StreamStateResponse]:
        while True:
            qpos = self.state[1 : 1 + self.lab.model.nq]
            yield StreamStateResponse(qpos=qpos.tolist(), collision=self.collision)
            await asyncio.sleep(1 / 60)

    async def get_equality(
        self, request: GetEqualityRequest, ctx, /
    ) -> GetEqualityResponse:
        self._raise_on_collision()
        eq = self.lab.model.equality(request.equality)
        return GetEqualityResponse(active=bool(self.data.eq_active[eq.id]))

    def _raise_on_collision(self) -> None:
        if self.collision is not None:
            error_msg = f"Collision: {self.collision.geom1} hit {self.collision.geom2}"
            raise ConnectError(Code.ABORTED, error_msg)

    async def list_devices(
        self, request: ListDevicesRequest, ctx, /
    ) -> ListDevicesResponse:
        devices = []
        for d in self.lab.devices:
            devices.append(DeviceProto(name=d.device_name, port=d.port))
        return ListDevicesResponse(devices=devices)

    async def reset(self, request: ResetRequest, ctx, /) -> ResetResponse:
        self.state = self.reset_sim()
        joints = self.lab.model.actuator_trnid[:, 0]
        self.ctrl = self.state[1 + self.lab.model.jnt_qposadr[joints]]
        self.collision = None
        return ResetResponse()

    async def get_time(self, request: GetTimeRequest, ctx, /) -> GetTimeResponse:
        return GetTimeResponse(time=self.data.time, speed=self.speed)

    async def set_speed(self, request: SetSpeedRequest, ctx, /) -> SetSpeedResponse:
        if not request.speed > 0:
            raise ConnectError(Code.INVALID_ARGUMENT, "speed must be more than 0")

        self.speed = request.speed
        return SetSpeedResponse()

    async def get_sensor(self, request: GetSensorRequest, ctx, /) -> GetSensorResponse:
        self._raise_on_collision()
        return GetSensorResponse(values=self.data.sensor(request.sensor).data.tolist())


def wait_for_port(url: str, port: int, timeout: float = 10.0) -> None:
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            socket.create_connection((url, port), timeout=0.2).close()
            return
        except OSError:
            time.sleep(0.05)
    raise TimeoutError(f"port {port} did not open")


def run_sim(sim_server: SimServer, sim_url: str) -> None:
    """
    Starts the SiLA server for the simulation as well as the
    MuJoCo simulation itself in a thread.
    """
    url = urlsplit(sim_url)
    if not url.port:
        raise ValueError("sim_url must include a port")
    if not url.hostname:
        raise ValueError("sim_url must include a hostname")

    def _run_server():
        config = Config()
        config.bind = [f"{url.hostname}:{url.port}"]
        # The device servers poll joints over one connection for the whole run.
        config.keep_alive_max_requests = sys.maxsize

        async def main():
            app = SimServiceASGIApplication(sim_server)
            await serve(app, config, shutdown_trigger=asyncio.Event().wait)

        asyncio.run(main())

    def _loop():
        next_step = time.monotonic()
        while True:
            sim_server.step()
            next_step += sim_server.lab.model.opt.timestep / sim_server.speed
            remaining = next_step - time.monotonic()
            if remaining > 0:
                time.sleep(remaining)

    threading.Thread(target=_run_server, daemon=True).start()
    wait_for_port(url.hostname, url.port)
    threading.Thread(target=_loop, daemon=True).start()

import asyncio
import threading
import time
from collections.abc import AsyncIterator
from copy import deepcopy
from typing import Any, Literal

import mujoco
import numpy as np
from connectrpc.code import Code
from connectrpc.errors import ConnectError
from connectrpc.method import IdempotencyLevel, MethodInfo, StreamType
from connectrpc.protocol import ProtocolType
from jaxtyping import Float
from loguru import logger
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
from ortools.sat.python import cp_model
from protobuf import DescService, message_from_json_value
from pydantic import BaseModel
from pyqwest import Client, HTTPTransport, HTTPVersion
from pyvoy import PyvoyServer

from aemulus.fdl import feature_service
from aemulus.sila2.SiLAFramework_pb import String
from aemulus.sila2.SiLAService_connect import SiLAServiceClient
from aemulus.sila2.SiLAService_pb import (
    Get_ImplementedFeatures_Parameters,
    GetFeatureDefinition_Parameters,
)
from aemulus.sim.v1.sim_connect import (
    SimService,
    SimServiceClient,
)
from aemulus.sim.v1.sim_pb import (
    AddModelRequest,
    AddModelResponse,
    Body,
    Collision,
    GetBodiesRequest,
    GetBodiesResponse,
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
    MoveJointsAndWaitRequest,
    MoveJointsAndWaitResponse,
    MoveJointsRequest,
    MoveJointsResponse,
    ResetRequest,
    ResetResponse,
    SetActuatorRequest,
    SetActuatorResponse,
    SetBodyPoseRequest,
    SetBodyPoseResponse,
    SetEqualityRequest,
    SetEqualityResponse,
    SetGravcompRequest,
    SetGravcompResponse,
    SetSpeedRequest,
    SetSpeedResponse,
    StreamStateRequest,
    StreamStateResponse,
    SweepRequest,
    SweepResponse,
)

AEMULUS = "AEMULUS/"

_SERVICES_CACHE: dict[tuple[str, str], DescService] = {}


def _check_contact(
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
        owner, _, local = body.removeprefix(AEMULUS).partition("/")
        if owner in labware_owners:
            kind = "labware"
        elif local in tools_by_owner.get(owner, frozenset()):
            kind = "tool"
        elif not local or model.body_weldid[body_id] == 0:
            kind = "static"
        else:
            kind = "moving"

        return (owner, kind, model.geom(g).name.removeprefix(AEMULUS))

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


def _assert_no_overlap(model: MjModel, data: MjData) -> None:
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
        body = model.body(model.geom_bodyid[g]).name.removeprefix(AEMULUS)
        if "/" in body and (model.geom_contype[g] or model.geom_conaffinity[g]):
            boxes.append((body.split("/")[0], lo, hi))
    if find_overlap(boxes):
        raise ValueError("geoms overlap")


def _get_lab_xml():
    return """
    <!-- Empty lab: floor, sky, and light. The Lab attaches the devices to this scene. -->
    <mujoco model="lab">
      <statistic center="0 0 0.35" extent="1.5"/>
      <!-- Elliptic friction cones with a high impratio stop a gripped plate from creeping out of the fingers. -->
      <option cone="elliptic" impratio="10"/>
      <visual>
        <headlight diffuse="0.5 0.5 0.5" ambient="0.35 0.35 0.35" specular="0 0 0"/>
        <rgba haze="0.82 0.86 0.9 1"/>
        <global azimuth="130" elevation="-20" offwidth="1280" offheight="960"/>
        <quality shadowsize="4096"/>
      </visual>

      <asset>
        <texture type="skybox" builtin="gradient" rgb1="0.82 0.86 0.9" rgb2="0.45 0.55 0.68" width="512" height="3072"/>
        <texture name="floor" type="2d" builtin="checker" mark="edge" rgb1="0.78 0.8 0.82" rgb2="0.72 0.74 0.76" markrgb="0.9 0.9 0.9" width="300" height="300"/>
        <material name="floor" texture="floor" texuniform="true" texrepeat="4 4" reflectance="0.15"/>
      </asset>

      <worldbody>
        <light pos="0.6 -0.6 1.6" dir="-0.4 0.4 -1" directional="true" diffuse="0.6 0.6 0.6"/>
        <geom name="floor" type="plane" size="0 0 0.05" material="floor"/>
      </worldbody>
    </mujoco>
    """


class SimServer(SimService):
    spec: MjSpec
    model: MjModel
    data: MjData
    mjb: bytes
    state: Float[np.ndarray, "nstate"]
    ctrl: Float[np.ndarray, "nu"]

    xml: str
    collision: Collision | None
    speed: float
    tools_by_owner: dict[str, frozenset[str]]
    labware_bodies: dict[str, str]

    def __init__(self):
        self.xml = _get_lab_xml()
        self.spec = mujoco.MjSpec.from_string(self.xml)
        self.collision = None
        self.speed = 1.0
        self.labware_bodies = {}
        self.lock = threading.Lock()

        self.recompile()

        _assert_no_overlap(self.model, self.data)
        self.run_sim()

    def run_sim(self) -> None:
        def _loop():
            next_step = time.monotonic()
            while True:
                self.step()
                next_step += self.model.opt.timestep / self.speed
                time.sleep(max(0, next_step - time.monotonic()))

        threading.Thread(target=_loop, daemon=True).start()

    def recompile(self):
        self.model = self.spec.compile()
        buf = np.empty(mujoco.mj_sizeModel(self.model), np.uint8)
        mujoco.mj_saveModel(self.model, None, buf)
        self.mjb = buf.tobytes()

        self.data = MjData(self.model)
        self.tools_by_owner = {
            t.name.removeprefix(AEMULUS).removesuffix("/tools"): frozenset(
                t.data.split()
            )
            for t in self.spec.texts
            if t.name.startswith(AEMULUS) and t.name.endswith("/tools")
        }
        self.labware_bodies = {
            owner: owner
            for t in self.spec.texts
            if t.name.startswith(AEMULUS) and t.name.endswith("/labware")
            for owner in [t.name.removeprefix(AEMULUS).removesuffix("/labware")]
        }
        self.state = self.reset_sim()
        self.reset_ctrl()

    def reset_ctrl(self):
        joints = self.model.actuator_trnid[:, 0]
        self.ctrl = self.state[1 + self.model.jnt_qposadr[joints]]

    def reset_sim(self) -> Float[np.ndarray, "nstate"]:
        spec = mjtState.mjSTATE_INTEGRATION
        mj_resetData(self.model, self.data)
        state = np.empty(mj_stateSize(self.model, spec))
        mj_getState(self.model, self.data, state, spec)
        return state

    def step(self) -> None:
        with self.lock:
            if self.collision is not None:
                return
            mj_setState(self.model, self.data, self.state, mjtState.mjSTATE_INTEGRATION)
            self.data.ctrl[:] = self.ctrl
            mj_step(self.model, self.data)
            next_state = np.empty_like(self.state)
            mj_getState(self.model, self.data, next_state, mjtState.mjSTATE_INTEGRATION)

            self.collision = _check_contact(
                self.model, self.data, self.labware_bodies, self.tools_by_owner
            )

            self.state = next_state

    async def get_joint(self, request: GetJointRequest, ctx, /) -> GetJointResponse:
        self._raise_on_collision()
        joint_name = f"{AEMULUS}{request.joint}"
        joint = self.model.joint(joint_name)
        position = self.state[1 + joint.qposadr[0]]
        velocity = self.state[1 + self.model.nq + joint.dofadr[0]]
        return GetJointResponse(position=position, velocity=velocity)

    async def set_actuator(
        self, request: SetActuatorRequest, ctx, /
    ) -> SetActuatorResponse:
        self._raise_on_collision()
        actuator_name = f"{AEMULUS}{request.actuator}"
        self.ctrl[self.model.actuator(actuator_name).id] = request.value
        return SetActuatorResponse()

    async def get_model(self, _request: GetModelRequest, ctx, /) -> GetModelResponse:
        return GetModelResponse(mjb=self.mjb)

    async def stream_state(
        self, request: StreamStateRequest, ctx, /
    ) -> AsyncIterator[StreamStateResponse]:
        while True:
            qpos = self.state[1 : 1 + self.model.nq]
            yield StreamStateResponse(qpos=qpos.tolist(), collision=self.collision)
            await asyncio.sleep(1 / 60)

    async def get_equality(
        self, request: GetEqualityRequest, ctx, /
    ) -> GetEqualityResponse:
        self._raise_on_collision()
        eq_name = f"{AEMULUS}{request.equality}"
        eq = self.model.equality(eq_name)
        body2 = self.model.body(self.model.eq_obj2id[eq.id]).name.removeprefix(AEMULUS)
        return GetEqualityResponse(active=bool(self.data.eq_active[eq.id]), body2=body2)

    def _raise_on_collision(self) -> None:
        if self.collision is not None:
            error_msg = f"Collision: {self.collision.geom1} hit {self.collision.geom2}"
            raise ConnectError(Code.ABORTED, error_msg)

    async def reset(self, request: ResetRequest, ctx, /) -> ResetResponse:
        with self.lock:
            self.recompile()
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
        sensor_name = f"{AEMULUS}{request.sensor}"
        return GetSensorResponse(values=self.data.sensor(sensor_name).data.tolist())

    async def add_model(self, request: AddModelRequest, ctx, /) -> AddModelResponse:
        with self.lock:
            child = MjSpec.from_file(request.mjcf_path)
            self.spec.attach(
                child, prefix=AEMULUS, frame=self.spec.worldbody.add_frame()
            )
            self.recompile()
        return AddModelResponse()

    async def get_bodies(self, request: GetBodiesRequest, ctx, /) -> GetBodiesResponse:
        with self.lock:
            bodies = [
                Body(
                    name=self.model.body(i).name.removeprefix(AEMULUS),
                    pos=self.data.xpos[i].tolist(),
                    quat=self.data.xquat[i].tolist(),
                    gravcomp=float(self.model.body_gravcomp[i]),
                )
                for i in range(self.model.nbody)
                if self.model.body(i).name.startswith(AEMULUS)
                and request.contains in self.model.body(i).name
            ]
        return GetBodiesResponse(bodies=bodies)

    async def set_body_pose(
        self, request: SetBodyPoseRequest, ctx, /
    ) -> SetBodyPoseResponse:
        with self.lock:
            body = self.model.body(f"{AEMULUS}{request.body}")
            jnt = self.model.body_jntadr[body.id]
            if jnt < 0 or self.model.jnt_type[jnt] != mujoco.mjtJoint.mjJNT_FREE:
                raise ConnectError(Code.INVALID_ARGUMENT, "body has no free joint")
            qadr = 1 + self.model.jnt_qposadr[jnt]
            vadr = 1 + self.model.nq + self.model.jnt_dofadr[jnt]
            POS_SIZE = 3
            QUAT_SIZE = 4
            VEL_SIZE = 6
            self.state[qadr : qadr + POS_SIZE] = request.pos
            self.state[qadr + POS_SIZE : qadr + POS_SIZE + QUAT_SIZE] = request.quat
            self.state[vadr : vadr + VEL_SIZE] = 0.0
        return SetBodyPoseResponse()

    async def set_equality(
        self, request: SetEqualityRequest, ctx, /
    ) -> SetEqualityResponse:
        with self.lock:
            eq = self.model.equality(f"{AEMULUS}{request.equality}").id
            if request.body2:
                self.model.eq_obj2id[eq] = self.model.body(
                    f"{AEMULUS}{request.body2}"
                ).id
                self.model.eq_data[eq, 0:3] = 0.0
                self.model.eq_data[eq, 3:6] = 0.0
                self.model.eq_data[eq, 6:10] = (1.0, 0.0, 0.0, 0.0)
            spec = mjtState.mjSTATE_INTEGRATION
            mj_setState(self.model, self.data, self.state, spec)
            self.data.eq_active[eq] = request.active
            mj_getState(self.model, self.data, self.state, spec)
        return SetEqualityResponse()

    async def set_gravcomp(
        self, request: SetGravcompRequest, ctx, /
    ) -> SetGravcompResponse:
        with self.lock:
            body = self.model.body(f"{AEMULUS}{request.body}")
            self.model.body_gravcomp[body.id] = request.value
        return SetGravcompResponse()

    async def move_joints(
        self, request: MoveJointsRequest, ctx, /
    ) -> MoveJointsResponse:
        for joint, pos in request.actuators.items():
            await self.set_actuator(SetActuatorRequest(actuator=joint, value=pos), ctx)
        return MoveJointsResponse()

    async def sweep(self, request: SweepRequest, ctx, /) -> SweepResponse:
        if request.duration <= 0:
            raise ConnectError(Code.INVALID_ARGUMENT, "duration must be positive")

        with self.lock:
            model = deepcopy(self.model)
            data = MjData(model)
            labware_bodies = deepcopy(self.labware_bodies)
            tools_by_owner = deepcopy(self.tools_by_owner)
            mj_setState(model, data, self.state, mjtState.mjSTATE_INTEGRATION)
            data.ctrl[:] = self.ctrl

        return await asyncio.to_thread(
            self._sweep,
            data,
            model,
            labware_bodies,
            tools_by_owner,
            request.actuators,
            request.duration,
        )

    def _sweep(
        self,
        data: MjData,
        model: MjModel,
        labware_bodies: dict[str, str],
        tools_by_owner: dict[str, frozenset[str]],
        actuators: dict[str, float],
        duration: float,
    ) -> SweepResponse:
        joints = {}
        for a, pos in actuators.items():
            act = model.actuator(f"{AEMULUS}{a}").id
            data.ctrl[act] = pos
            joints[model.actuator_trnid[act, 0]] = pos
        start = data.time
        while data.time - start < duration:
            mj_step(model, data)
            if c := _check_contact(model, data, labware_bodies, tools_by_owner):
                return SweepResponse(collision=c, time=data.time - start, arrived=False)
            if (
                all(
                    abs(data.qpos[model.jnt_qposadr[j]] - pos) < 1e-3
                    or abs(data.qvel[model.jnt_dofadr[j]]) < 1e-3
                    for j, pos in joints.items()
                )
                and data.time - start > 0.02
            ):
                return SweepResponse(time=data.time - start, arrived=True)
        return SweepResponse(time=data.time - start, arrived=False)

    def _actuator_qpos(self, actuator: str) -> float:
        joint = self.model.actuator_trnid[
            self.model.actuator(f"{AEMULUS}{actuator}").id, 0
        ]
        return self.state[1 + self.model.jnt_qposadr[joint]]

    def _actuator_vels(self, actuator: str) -> float:
        joint = self.model.actuator_trnid[
            self.model.actuator(f"{AEMULUS}{actuator}").id, 0
        ]
        return self.state[1 + self.model.nq + self.model.jnt_dofadr[joint]]

    async def move_joints_and_wait(
        self, request: MoveJointsAndWaitRequest, ctx, /
    ) -> AsyncIterator[MoveJointsAndWaitResponse]:
        for actuator, pos in request.actuators.items():
            await self.set_actuator(
                SetActuatorRequest(actuator=actuator, value=pos), ctx
            )
        while True:
            self._raise_on_collision()
            yield MoveJointsAndWaitResponse(
                qpos=self.state[1 : 1 + self.model.nq].tolist()
            )
            await asyncio.sleep(1 / 60 / self.speed)
            if all(
                abs(self._actuator_qpos(a) - pos) < 1e-3
                or abs(self._actuator_vels(a)) < 1e-3
                for a, pos in request.actuators.items()
            ):
                return


async def load(sim_url: str, mjcf_path: str):
    http = Client(HTTPTransport(http_version=HTTPVersion.HTTP2))
    sim = SimServiceClient(sim_url, protocol=ProtocolType.GRPC, http_client=http)
    await sim.add_model(AddModelRequest(mjcf_path=mjcf_path))


def sim_server(host: str = "127.0.0.1", port: int = 50051) -> PyvoyServer:
    return PyvoyServer("aemulus.sim_app:app", address=host, port=port)


class WorkflowProtocol(BaseModel):
    mjcf_path: str
    name: str
    resources: dict[str, str]
    named_steps: dict[str, dict[str, list[Command]]]  # resource -> name -> commands
    workflow_tasks: list[WorkflowTask]


class Command(BaseModel):
    command: str
    params: dict[str, Any] = {}
    duration: int


class WorkflowTask(BaseModel):
    id: str
    resources: list[str]
    after: list[str]
    workflow_steps: list[WorkflowStep]


class WorkflowStep(BaseModel):
    """Either a named_step of its resource, or one command."""

    resource: str
    named_step: str | None = None

    command: str | None = None
    params: dict[str, Any] = {}
    duration: int | None = None


async def run_cmd(
    sila_server_url: str,
    command_identifier: str,
    params: dict,
):
    http = Client(HTTPTransport(http_version=HTTPVersion.HTTP2))
    sila = SiLAServiceClient(
        sila_server_url, protocol=ProtocolType.GRPC, http_client=http
    )

    key = (sila_server_url, command_identifier)
    if key in _SERVICES_CACHE:
        service = _SERVICES_CACHE[key]
    else:
        ids = (
            await sila.get_implemented_features(Get_ImplementedFeatures_Parameters())
        ).ImplementedFeatures

        for i in ids:
            fdl = await sila.get_feature_definition(
                GetFeatureDefinition_Parameters(FeatureIdentifier=String(value=i.value))
            )
            if not fdl.FeatureDefinition:
                continue
            service = feature_service(fdl.FeatureDefinition.value)
            if any(m.name == command_identifier for m in service.methods):
                break
        else:
            raise ValueError(
                f"no feature of {sila_server_url} has {command_identifier}"
            )
        _SERVICES_CACHE[key] = service
    methods = {x.name: x for x in service.methods}

    def info(name, stream=StreamType.UNARY):
        return MethodInfo(
            name=name,
            service_name=service.type_name,
            input=methods[name].input.type,
            output=methods[name].output.type,
            idempotency_level=IdempotencyLevel.UNKNOWN,
            stream_type=stream,
        )

    res = await sila.execute_unary(
        request=message_from_json_value(methods[command_identifier].input.type, params),
        method=info(command_identifier),
    )

    if f"{command_identifier}_Result" not in methods:
        return res
    uuid = res.commandExecutionUUID
    async for s in sila.execute_server_stream(
        request=uuid,
        method=info(f"{command_identifier}_Info", StreamType.SERVER_STREAM),
    ):
        if s.commandStatus >= 2:
            break
    return await sila.execute_unary(
        request=uuid, method=info(f"{command_identifier}_Result")
    )


def _commands(w: WorkflowProtocol, step: WorkflowStep) -> list[Command]:
    if step.named_step is not None:
        return w.named_steps[step.resource][step.named_step]
    assert step.command is not None and step.duration is not None
    return [Command(command=step.command, params=step.params, duration=step.duration)]


def _tasks_to_schedule(protocol: WorkflowProtocol) -> dict[str, int]:
    m = cp_model.CpModel()
    horizon = 0

    for task in protocol.workflow_tasks:
        for step in task.workflow_steps:
            command = _commands(protocol, step)
            horizon += sum(c.duration for c in command)

    start, end, interval = {}, {}, {}
    for t in protocol.workflow_tasks:
        start[t.id] = m.new_int_var(0, horizon, f"{t.id}_start")
        end[t.id] = m.new_int_var(0, horizon, f"{t.id}_end")
        duration = sum(
            c.duration for s in t.workflow_steps for c in _commands(protocol, s)
        )
        interval[t.id] = m.new_interval_var(start[t.id], duration, end[t.id], t.id)

    for t in protocol.workflow_tasks:
        for a in t.after:
            m.add(start[t.id] >= end[a])

    for r in {r for t in protocol.workflow_tasks for r in t.resources}:
        m.add_no_overlap(
            [interval[t.id] for t in protocol.workflow_tasks if r in t.resources]
        )

    makespan = m.new_int_var(0, horizon, "makespan")
    m.add_max_equality(makespan, list(end.values()))
    m.minimize(makespan)

    solver = cp_model.CpSolver()
    solver.solve(m)
    return {t.id: solver.value(start[t.id]) for t in protocol.workflow_tasks}


async def run_workflow(workflow: WorkflowProtocol):
    async def _run_task(task: WorkflowTask, devices: dict[str, str]):
        for step in task.workflow_steps:
            try:
                commands = _commands(workflow, step)
                for command in commands:
                    await run_cmd(
                        devices[step.resource], command.command, command.params
                    )
            except Exception as e:
                logger.error(f"{task.id} failed: {e}")
                raise

    schedule = _tasks_to_schedule(workflow)
    running: dict[str, tuple[asyncio.Task, WorkflowTask]] = {}

    while schedule:
        for a, _ in running.values():
            if a.done() and (e := a.exception()) is not None:
                raise e

        for task_id in sorted(schedule, key=lambda t: schedule[t]):
            task = next(t for t in workflow.workflow_tasks if t.id == task_id)
            busy = {r for a, t in running.values() if not a.done() for r in t.resources}
            waiting = any(
                a not in running or not running[a][0].done() for a in task.after
            )
            if waiting or busy & set(task.resources):
                continue
            running[task_id] = (
                asyncio.create_task(
                    _run_task(task, workflow.resources), eager_start=True
                ),
                task,
            )
            del schedule[task_id]
        await asyncio.sleep(0.1)
    await asyncio.gather(*(a for a, _ in running.values()))

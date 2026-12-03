"""Take a plate from the fridge, shake it, read it in the CytoFLEX, and put it back (pass --view for the viewer)."""

import argparse
import asyncio
import sys
from contextlib import aclosing
from pathlib import Path

import mujoco.viewer
from aemulus.lab import load_lab, wait_for_port
from aemulus.sila2.Pf400_connect import Pf400Client
from aemulus.sila2.Pf400_pb import MoveGripper_Parameters, MoveJoints_Parameters
from aemulus.sila2.PlateHotel_connect import PlateHotelClient
from aemulus.sila2.PlateHotel_pb import (
    CloseDoor_Parameters,
    OpenDoor_Parameters,
    Subscribe_Occupied_Parameters,
)
from aemulus.sila2.PlateReader_connect import PlateReaderClient
from aemulus.sila2.PlateReader_pb import (
    CloseDrawer_Parameters,
    OpenDrawer_Parameters,
    Read_Parameters,
)
from aemulus.sila2.ShakerController_connect import ShakerControllerClient
from aemulus.sila2.ShakerController_pb import (
    LockPlate_Parameters,
    StartShaking_Parameters,
    StopShaking_Parameters,
    UnlockPlate_Parameters,
)
from aemulus.sila2.SiLAFramework_pb import ExecutionInfo, Integer, Real
from connectrpc.protocol import ProtocolType
from pyqwest import Client, HTTPTransport, HTTPVersion

LAB = Path(__file__).parent.parent / "labs/fridge.json"
SAFE_Z = 0.38  # the plate bottom is then 17 mm above the CytoFLEX top (0.401 m)
GRIPPER_OPEN = 0.030
# The PF400 carries a plate this much above a fridge shelf, so the plate does not rub on the shelf.
SHELF_LIFT = 0.003
# The PF400 releases a plate this much above a shaker or a tray, so the plate drops into place.
DROP = 0.009
SHAKE_RPM = 1000
SHAKE_SECONDS = 5.0
READ_SECONDS = 5.0


async def wait(confirmation, info, result, timeout=20):
    command = confirmation.commandExecutionUUID
    if command is None:
        raise RuntimeError("Missing command execution UUID")
    async with asyncio.timeout(timeout), aclosing(info(command)) as statuses:
        async for status in statuses:
            if status.commandStatus == ExecutionInfo.CommandStatus.finishedWithError:
                await result(command)  # raises the server error
            if status.commandStatus == ExecutionInfo.CommandStatus.finishedSuccessfully:
                await result(command)
                return
        raise RuntimeError("Command ended without a result")


class Arm:
    def __init__(self, client, positions):
        self.client = client
        self.positions = positions

    def pose(self, name, z=None):
        p = self.positions[name]
        return (p["z"] if z is None else z, p["shoulder"], p["elbow"], p["wrist"])

    async def move(self, name, z=None):
        height, shoulder, elbow, wrist = self.pose(name, z)
        confirmation = await self.client.move_joints(
            MoveJoints_Parameters(
                Z=Real(value=height),
                Shoulder=Real(value=shoulder),
                Elbow=Real(value=elbow),
                Wrist=Real(value=wrist),
            )
        )
        await wait(
            confirmation, self.client.move_joints_info, self.client.move_joints_result
        )

    async def grip(self, position):
        confirmation = await self.client.move_gripper(
            MoveGripper_Parameters(Position=Real(value=position))
        )
        await wait(
            confirmation, self.client.move_gripper_info, self.client.move_gripper_result
        )

    async def pick(self, station):
        # From above: the gripper is open and the arm is at SAFE_Z.
        await self.move(station, SAFE_Z)
        await self.move(station)
        await self.grip(0.0)
        await self.move(station, SAFE_Z)

    async def place(self, station):
        # Through home: a direct joint move can swing the plate into the PF400 column.
        await self.move("home", SAFE_Z)
        await self.move(station, SAFE_Z)
        await self.move(station, self.positions[station]["z"] + DROP)
        await asyncio.sleep(0.5)
        await self.grip(GRIPPER_OPEN)
        await self.move(station, SAFE_Z)

    async def pick_from_fridge(self, slot):
        # From the side: the arm goes down outside the door, then straight into the slot.
        z = self.positions[slot]["z"]
        await self.move("fridge_out", SAFE_Z)
        await self.move("fridge_out", z)
        await self.move(slot)
        await self.grip(0.0)
        await self.move(slot, z + SHELF_LIFT)
        await self.move("fridge_out", z + SHELF_LIFT)
        await self.move("fridge_out", SAFE_Z)

    async def place_in_fridge(self, slot):
        z = self.positions[slot]["z"]
        await self.move("home", SAFE_Z)
        await self.move("fridge_out", SAFE_Z)
        await self.move("fridge_out", z + SHELF_LIFT)
        await self.move(slot, z + SHELF_LIFT)
        await asyncio.sleep(0.5)
        await self.grip(GRIPPER_OPEN)
        await self.move("fridge_out", z + SHELF_LIFT)
        await self.move("fridge_out", SAFE_Z)


async def occupied(fridge):
    async with aclosing(
        fridge.subscribe_occupied(Subscribe_Occupied_Parameters())
    ) as stream:
        async for message in stream:
            return [i for i, slot in enumerate(message.Occupied, 1) if slot.value]


async def main(view=False):
    if view and sys.platform == "darwin" and mujoco.viewer._MJPYTHON is None:  # ty: ignore[missing-attribute]
        raise SystemExit("On macOS use: uv run mjpython examples/fridge_demo.py --view")
    lab = load_lab(LAB)
    positions = next(
        d for d in lab.lab_setup.builtin if d.name == "pf400"
    ).named_positions
    if view:
        lab.view()
    for port in (50052, 50054, 50055, 50056):
        wait_for_port("127.0.0.1", port)

    def connect(client, port, transport):
        return client(
            f"http://127.0.0.1:{port}",
            protocol=ProtocolType.GRPC,
            timeout_ms=60000,
            http_client=Client(transport),
        )

    async with (
        HTTPTransport(http_version=HTTPVersion.HTTP2) as transport,
        connect(Pf400Client, 50052, transport) as pf400,
        connect(PlateHotelClient, 50055, transport) as fridge,
        connect(ShakerControllerClient, 50056, transport) as shaker,
        connect(PlateReaderClient, 50054, transport) as reader,
    ):
        arm = Arm(pf400, positions)
        await asyncio.sleep(1)  # the plates settle on the shelves
        print("Fridge slots with a plate:", await occupied(fridge))
        await arm.grip(GRIPPER_OPEN)
        await arm.move("home")

        # Step 1: take the plate from slot 1 and shake it.
        await fridge.open_door(OpenDoor_Parameters())
        await arm.pick_from_fridge("slot_1")
        await fridge.close_door(CloseDoor_Parameters())
        await arm.place("shaker_1")
        await shaker.lock_plate(LockPlate_Parameters())
        await shaker.start_shaking(
            StartShaking_Parameters(Speed=Integer(value=SHAKE_RPM))
        )
        await asyncio.sleep(SHAKE_SECONDS)
        await shaker.stop_shaking(StopShaking_Parameters())
        await shaker.unlock_plate(UnlockPlate_Parameters())
        print(f"Shaken ({SHAKE_SECONDS} s at {SHAKE_RPM} rpm)")

        # Step 2: read the plate in the CytoFLEX.
        await reader.open_drawer(OpenDrawer_Parameters())
        await arm.pick("shaker_1")
        await arm.place("cytoflex_tray")
        await arm.move("home")
        await reader.close_drawer(CloseDrawer_Parameters())
        confirmation = await reader.read(
            Read_Parameters(Duration=Real(value=READ_SECONDS))
        )
        await wait(
            confirmation,
            reader.read_info,
            reader.read_result,
            timeout=READ_SECONDS + 10,
        )
        print(f"Read done ({READ_SECONDS} s)")

        # Step 3: put the plate back into slot 1.
        await reader.open_drawer(OpenDrawer_Parameters())
        await arm.pick("cytoflex_tray")
        await fridge.open_door(OpenDoor_Parameters())
        await arm.place_in_fridge("slot_1")
        await arm.move("home")
        await fridge.close_door(CloseDoor_Parameters())
        await reader.close_drawer(CloseDrawer_Parameters())

        slots = await occupied(fridge)
        print("Fridge slots with a plate:", slots)
        if slots != [1, 2, 3]:
            raise RuntimeError("plate_1 is not back in slot 1")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--view", action="store_true", help="open the MuJoCo viewer")
    asyncio.run(main(parser.parse_args().view))

"""Move a plate from the nest into the CytoFLEX, read it, and bring it back (pass --view for the viewer)."""

import argparse
import asyncio
import sys
from contextlib import aclosing
from pathlib import Path

import mujoco.viewer
import numpy as np
from aemulus.lab import load_lab, wait_for_port
from aemulus.sila2.Pf400_connect import Pf400Client
from aemulus.sila2.Pf400_pb import MoveGripper_Parameters, MoveJoints_Parameters
from aemulus.sila2.PlateReader_connect import PlateReaderClient
from aemulus.sila2.PlateReader_pb import (
    CloseDrawer_Parameters,
    OpenDrawer_Parameters,
    Read_Parameters,
)
from aemulus.sila2.SiLAFramework_pb import ExecutionInfo, Real
from connectrpc.protocol import ProtocolType
from pyqwest import Client, HTTPTransport, HTTPVersion

LAB = Path(__file__).parent.parent / "labs/cytoflex.json"
SAFE_Z = 0.27
GRIPPER_OPEN = 0.030
READ_SECONDS = 5.0
# The plate origin is the center of its bottom. The tray moves it by the drawer travel (0.16 m).
PLATE_ON_TRAY = (-0.12, -0.97, 0.089)
PLATE_ON_NEST = (0.12, -0.46, 0.280)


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


def pose(positions, name, z=None):
    p = positions[name]
    return (p["z"] if z is None else z, p["shoulder"], p["elbow"], p["wrist"])


async def move_joints(arm, joints):
    height, shoulder, elbow, wrist = joints
    confirmation = await arm.move_joints(
        MoveJoints_Parameters(
            Z=Real(value=height),
            Shoulder=Real(value=shoulder),
            Elbow=Real(value=elbow),
            Wrist=Real(value=wrist),
        )
    )
    await wait(confirmation, arm.move_joints_info, arm.move_joints_result)


async def move_gripper(arm, position):
    confirmation = await arm.move_gripper(
        MoveGripper_Parameters(Position=Real(value=position))
    )
    await wait(confirmation, arm.move_gripper_info, arm.move_gripper_result)


async def transfer(arm, positions, start, end):
    # The arm starts above `start` at SAFE_Z with the gripper open, and ends above `end`.
    await move_joints(arm, pose(positions, start))
    await move_gripper(arm, 0.0)
    await move_joints(arm, pose(positions, start, SAFE_Z))
    await move_joints(arm, pose(positions, end, SAFE_Z))
    # Release the plate 9 mm above the support, so it drops into place.
    await move_joints(arm, pose(positions, end, positions[end]["z"] + 0.009))
    await asyncio.sleep(0.5)
    await move_gripper(arm, GRIPPER_OPEN)
    await move_joints(arm, pose(positions, end, SAFE_Z))


def check_plate(lab, expected, place):
    position = lab.labware_pos("plate")
    if not np.allclose(position, expected, atol=0.003):
        raise RuntimeError(f"Plate did not reach {place}: {position}")
    print(f"Plate reached {place} at {position.round(4).tolist()} m")


async def main(view=False):
    if view and sys.platform == "darwin" and mujoco.viewer._MJPYTHON is None:  # ty: ignore[missing-attribute]
        raise SystemExit(
            "On macOS use: uv run mjpython examples/cytoflex_demo.py --view"
        )
    lab = load_lab(LAB)
    positions = next(
        d for d in lab.lab_setup.builtin if d.name == "pf400"
    ).named_positions
    if view:
        lab.view()
    wait_for_port("127.0.0.1", 50052)
    wait_for_port("127.0.0.1", 50054)
    async with (
        HTTPTransport(http_version=HTTPVersion.HTTP2) as transport,
        Pf400Client(
            "http://127.0.0.1:50052",
            protocol=ProtocolType.GRPC,
            timeout_ms=20000,
            http_client=Client(transport),
        ) as arm,
        PlateReaderClient(
            "http://127.0.0.1:50054",
            protocol=ProtocolType.GRPC,
            timeout_ms=60000,
            http_client=Client(transport),
        ) as reader,
    ):
        await move_gripper(arm, GRIPPER_OPEN)
        await move_joints(arm, pose(positions, "home"))

        # Step 1: put the plate into the CytoFLEX.
        await reader.open_drawer(OpenDrawer_Parameters())
        await move_joints(arm, pose(positions, "nest", SAFE_Z))
        await transfer(arm, positions, "nest", "cytoflex_tray")
        check_plate(lab, PLATE_ON_TRAY, "the CytoFLEX tray")
        await move_joints(arm, pose(positions, "home"))
        await reader.close_drawer(CloseDrawer_Parameters())

        # Step 2: read the plate.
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

        # Step 3: bring the plate back to the nest.
        await reader.open_drawer(OpenDrawer_Parameters())
        await move_joints(arm, pose(positions, "cytoflex_tray", SAFE_Z))
        await transfer(arm, positions, "cytoflex_tray", "nest")
        await move_joints(arm, pose(positions, "home"))
        await reader.close_drawer(CloseDrawer_Parameters())
        check_plate(lab, PLATE_ON_NEST, "the nest")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--view", action="store_true", help="open the MuJoCo viewer")
    asyncio.run(main(parser.parse_args().view))

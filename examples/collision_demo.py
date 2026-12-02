"""Turn the PF400 into the STARlet and report the collision (open the web viewer to see it)."""

import asyncio

import numpy as np
from aemulus.device import Server
from aemulus.devices.pf400 import PF400
from aemulus.devices.starlet import STARlet
from aemulus.lab import LabSetup, create_lab, wait_for_port
from aemulus.sila2.Pf400_connect import Pf400Client
from aemulus.sila2.Pf400_pb import MoveJoints_Parameters
from aemulus.sila2.SiLAFramework_pb import ExecutionInfo, Real
from connectrpc.errors import ConnectError
from connectrpc.protocol import ProtocolType
from pyqwest import Client, HTTPTransport, HTTPVersion

# The same layout as the STARlet demo: the PF400 stands in front of the STARlet.
# At 5 cm height, the outer link reaches the STARlet base when the shoulder turns past 0.65 rad.
LOW_Z = 0.05
SAFE_POSE = (LOW_Z, 0.0, np.pi, np.pi)
CRASH_POSE = (LOW_Z, 0.9, np.pi, np.pi)


async def move_joints(
    arm: Pf400Client, pose: tuple[float, float, float, float]
) -> None:
    z, shoulder, elbow, wrist = pose
    confirmation = await arm.move_joints(
        MoveJoints_Parameters(
            Z=Real(value=z),
            Shoulder=Real(value=shoulder),
            Elbow=Real(value=elbow),
            Wrist=Real(value=wrist),
        )
    )
    command = confirmation.commandExecutionUUID
    if command is None:
        raise RuntimeError("Missing command execution UUID")
    finished = (
        ExecutionInfo.CommandStatus.finishedSuccessfully,
        ExecutionInfo.CommandStatus.finishedWithError,
    )
    async with asyncio.timeout(30):
        async for status in arm.move_joints_info(command):
            if status.commandStatus in finished:
                break
    # The result call raises the server error, which contains the collision text.
    await arm.move_joints_result(command)


async def main() -> None:
    lab = create_lab(
        LabSetup(
            sim_url="http://127.0.0.1:50051",
            builtin=[
                STARlet(
                    name="starlet",
                    server=Server(url="127.0.0.1", port=50053),
                    pos=(0, 0, 0),
                ),
                PF400(
                    name="pf400",
                    server=Server(url="127.0.0.1", port=50052),
                    pos=(-0.22, -0.57, 0),
                ),
            ],
        )
    )
    wait_for_port("127.0.0.1", 50052)
    async with (
        HTTPTransport(http_version=HTTPVersion.HTTP2) as transport,
        Pf400Client(
            "http://127.0.0.1:50052",
            protocol=ProtocolType.GRPC,
            timeout_ms=30000,
            http_client=Client(transport),
        ) as arm,
    ):
        await move_joints(arm, SAFE_POSE)
        print("The PF400 is low in front of the STARlet. Turning the shoulder now.")
        try:
            await move_joints(arm, CRASH_POSE)
        except ConnectError as error:
            print(f"The move failed as expected: {error.message}")
        else:
            raise RuntimeError("The PF400 did not hit the STARlet")

    print("The sim is stopped at the collision. Press Ctrl+C to exit.")
    lab.keep_alive()


if __name__ == "__main__":
    asyncio.run(main())

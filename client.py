import asyncio

from aemulus import load, sim_server
from aemulus.sim.v1.sim_connect import SimServiceClient
from aemulus.sim.v1.sim_pb import (
    EventType,
    SetEqualityRequest,
    StreamEventRequest,
    WeldChanged,
)
from aemulus.simulation import sim_client
from connectrpc.code import Code
from connectrpc.errors import ConnectError
from connectrpc.protocol import ProtocolType
from pyqwest import Client, HTTPTransport, HTTPVersion


async def main():
    url = "http://127.0.0.1:50051"
    async with sim_client(url) as sim:

        async def listen():
            req = StreamEventRequest(
                event_types=[
                    # EventType.WELD_CHANGED,
                    EventType.SENSOR_THRESHOLD_CROSSED,
                ],
                thresholds={"pad": 5.0},
            )

            try:
                async for event in sim.stream_event(req):
                    print(event)
            except ConnectError as e:
                if e.code != Code.CANCELED:
                    raise

        task = asyncio.create_task(listen())
        await asyncio.sleep(0.5)
        await sim.set_equality(SetEqualityRequest(equality="hold", active=False))
        await asyncio.sleep(2)
        task.cancel()


if __name__ == "__main__":
    asyncio.run(main())

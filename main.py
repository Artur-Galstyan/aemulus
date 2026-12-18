import asyncio

from aemulus.simulation import load, sim_server


async def main():
    # mjcf_path = "examples/fridge/lab.xml"
    mjcf_path = "examples/events/lab.xml"
    async with sim_server(port=50051) as server:  # port=0: the OS picks a free port
        url = f"http://127.0.0.1:{server.listener_port}"  # the real port, read back
        await load(url, mjcf_path)
        await server.wait()


if __name__ == "__main__":
    asyncio.run(main())

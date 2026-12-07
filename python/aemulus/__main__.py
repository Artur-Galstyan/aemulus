import asyncio
from pathlib import Path

import fire

from aemulus import WorkflowProtocol, load, run_workflow, sim_server


def sim(mjcf_path: str, host: str = "127.0.0.1", port: int = 50051):
    """Starts the sim server with a lab and runs until Ctrl+C."""

    async def go():
        async with sim_server(host, port) as server:
            await load(f"http://127.0.0.1:{server.listener_port}", mjcf_path)
            await server.wait()

    asyncio.run(go())


def run(protocol: str, port: int = 50051):
    """Starts the sim server with the protocol's lab, then runs the protocol."""
    path = Path(protocol)
    workflow = WorkflowProtocol.model_validate_json(path.read_text())

    async def go():
        async with sim_server("127.0.0.1", port) as server:
            await load(
                f"http://127.0.0.1:{server.listener_port}",
                str(path.parent / workflow.mjcf_path),
            )
            await run_workflow(workflow)

    asyncio.run(go())


if __name__ == "__main__":
    fire.Fire({"sim": sim, "run": run})

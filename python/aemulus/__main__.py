import asyncio
from pathlib import Path

import fire

from aemulus import SimServer, WorkflowProtocol, run_workflow


def sim(mjcf_path: str, sim_url: str = "http://localhost:50051"):
    """Starts the sim server with a lab and runs until Ctrl+C."""

    async def go():
        await SimServer(sim_url).load(mjcf_path)
        await asyncio.Event().wait()

    asyncio.run(go())


def run(protocol: str, sim_url: str = "http://localhost:50051"):
    """Starts the sim server with the protocol's lab, then runs the protocol."""
    path = Path(protocol)
    workflow = WorkflowProtocol.model_validate_json(path.read_text())

    async def go():
        await SimServer(sim_url).load(str(path.parent / workflow.mjcf_path))
        await run_workflow(workflow)

    asyncio.run(go())


if __name__ == "__main__":
    fire.Fire({"sim": sim, "run": run})

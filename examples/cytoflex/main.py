import asyncio
from pathlib import Path

from aemulus import SimServer, WorkflowProtocol, run_workflow


async def main():
    sim_server = SimServer("http://localhost:50051")
    path = Path(__file__).parent / "demo.json"
    workflow = WorkflowProtocol.model_validate_json(path.read_text())
    mjcf_path = str(path.parent / workflow.mjcf_path)

    await sim_server.load(mjcf_path)
    await run_workflow(workflow)


if __name__ == "__main__":
    asyncio.run(main())

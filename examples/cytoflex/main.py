import asyncio
from pathlib import Path

from aemulus import WorkflowProtocol, load, run_workflow, sim_server


async def main():
    path = Path(__file__).parent / "demo.json"
    workflow = WorkflowProtocol.model_validate_json(path.read_text())

    async with sim_server() as server:
        await load(
            f"http://127.0.0.1:{server.listener_port}",
            str(path.parent / workflow.mjcf_path),
        )
        await run_workflow(workflow)


if __name__ == "__main__":
    asyncio.run(main())

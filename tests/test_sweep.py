import asyncio
from pathlib import Path

from aemulus import SimServer
from aemulus.sim.v1.sim_pb import AddModelRequest, SweepRequest

EXAMPLES = Path(__file__).parent.parent / "examples"
LAB = EXAMPLES / "fridge/lab.xml"


def sweep(actuators: dict[str, float]):
    async def go():
        sim = SimServer()
        await sim.add_model(AddModelRequest(mjcf_path=str(LAB)), None)
        return await sim.sweep(SweepRequest(actuators=actuators, duration=10), None)

    return asyncio.run(go())


def test_sweep_into_shaker_collides():
    r = sweep({"pf400/j1_z": 0.0, "pf400/j2_shoulder": -1.5, "pf400/j3_elbow": 1.0})
    assert r.collision is not None
    assert not r.arrived


def test_free_sweep_arrives():
    r = sweep({"pf400/j1_z": 0.15})
    assert r.collision is None
    assert r.arrived


def test_add_model_during_sweep_keeps_the_old_model():
    async def go():
        sim = SimServer()
        await sim.add_model(AddModelRequest(mjcf_path=str(LAB)), None)
        nbody = sim.model.nbody
        # a spinning shaker never arrives, so the sweep runs its full duration
        sweep = asyncio.create_task(
            sim.sweep(
                SweepRequest(actuators={"shaker_1/shake": 300.0}, duration=60), None
            )
        )
        await asyncio.sleep(0.1)
        await sim.add_model(
            AddModelRequest(mjcf_path=str(EXAMPLES / "dual_pf400/lab.xml")), None
        )
        assert not sweep.done()
        assert sim.model.nbody > nbody
        return await sweep

    r = asyncio.run(go())
    assert r.collision is None
    assert r.time >= 60

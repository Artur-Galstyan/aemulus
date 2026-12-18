import asyncio
from pathlib import Path

from aemulus import SimServer
from aemulus.sim.v1.sim_pb import (
    AddModelRequest,
    EventType,
    MoveJointsRequest,
    ResetRequest,
    SetEqualityRequest,
    StreamEventRequest,
)

EXAMPLES = Path(__file__).parent.parent / "examples"
ALL = list(EventType)


async def stream(sim: SimServer, request: StreamEventRequest, action, seconds=1.0):
    """Subscribe, run `action`, and return the event names the stream sent."""
    events = []

    async def listen():
        async for e in sim.stream_event(request, None):
            events.append(e)

    task = asyncio.create_task(listen())
    await asyncio.sleep(0.05)
    await action()
    await asyncio.sleep(seconds)
    task.cancel()
    return events


def run(lab: str, request: StreamEventRequest, action, seconds=1.0):
    async def go():
        sim = SimServer()
        await sim.add_model(AddModelRequest(mjcf_path=str(EXAMPLES / lab)), None)
        return await stream(sim, request, lambda: action(sim), seconds)

    return asyncio.run(go())


def drop(sim: SimServer):
    return sim.set_equality(SetEqualityRequest(equality="hold", active=False), None)


def test_drop_sends_weld_then_sensor_crossing():
    # The box hangs on "hold"; releasing it must report the release first, then the landing on the pad.
    # The box bounces once, so the pad can cross 5 more than once, but it must end up resting on the pad.
    events = run(
        "events/lab.xml",
        StreamEventRequest(event_types=ALL, thresholds={"pad": 5.0}),
        drop,
    )
    weld, *crossings = events
    assert weld.event.field == "weld_changed"
    assert weld.event.value.equality == "hold"
    assert not weld.event.value.active
    assert crossings and all(e.event.field == "sensor_crossed" for e in crossings)
    assert crossings[-1].event.value.value >= 5.0
    assert weld.time <= crossings[0].time


def test_filter_drops_unrequested_types():
    # A client that only asks for sensor crossings must not see the weld change.
    req = StreamEventRequest(
        event_types=[EventType.SENSOR_THRESHOLD_CROSSED], thresholds={"pad": 5.0}
    )
    events = run("events/lab.xml", req, drop)
    assert events and all(e.event.field == "sensor_crossed" for e in events)


def test_late_subscriber_gets_no_replay():
    async def go():
        sim = SimServer()
        await sim.add_model(
            AddModelRequest(mjcf_path=str(EXAMPLES / "events/lab.xml")), None
        )
        await drop(sim)
        await asyncio.sleep(0.2)

        async def nothing():
            pass

        return await stream(sim, StreamEventRequest(event_types=ALL), nothing, 0.3)

    assert asyncio.run(go()) == []


def test_reset_sends_reset():
    async def reset(sim: SimServer):
        await sim.reset(ResetRequest(), None)

    events = run("events/lab.xml", StreamEventRequest(event_types=ALL), reset, 0.2)
    assert [e.event.field for e in events] == ["reset"]


def test_collision_is_sent_once():
    # Driving the PF400 into a shaker must report the collision exactly once, with both parts named.
    async def crash(sim: SimServer):
        joints = {"pf400/j1_z": 0.0, "pf400/j2_shoulder": -1.5, "pf400/j3_elbow": 1.0}
        await sim.move_joints(MoveJointsRequest(actuators=joints), None)

    events = run("fridge/lab.xml", StreamEventRequest(event_types=ALL), crash, 5.0)
    assert [e.event.field for e in events] == ["collision"]
    c = events[0].event.value
    assert c.geom1 and c.geom2
    assert events[0].time > 0


def test_sim_app_starts_without_event_loop():
    # pyvoy imports sim_app before any event loop runs, so SimServer() must not need one.
    import aemulus.sim_app  # noqa: F401

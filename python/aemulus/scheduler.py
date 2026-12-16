import asyncio
from typing import Any

from connectrpc.method import IdempotencyLevel, MethodInfo, StreamType
from connectrpc.protocol import ProtocolType
from loguru import logger
from ortools.sat.python import cp_model
from protobuf import DescService, message_from_json_value
from pydantic import BaseModel
from pyqwest import Client, HTTPTransport, HTTPVersion

from aemulus.fdl import feature_service
from aemulus.sila2.SiLAFramework_pb import String
from aemulus.sila2.SiLAService_connect import SiLAServiceClient
from aemulus.sila2.SiLAService_pb import (
    Get_ImplementedFeatures_Parameters,
    GetFeatureDefinition_Parameters,
)

_SERVICES_CACHE: dict[tuple[str, str], DescService] = {}


class WorkflowProtocol(BaseModel):
    mjcf_path: str
    name: str
    resources: dict[str, str]
    named_steps: dict[str, dict[str, list[Command]]]  # resource -> name -> commands
    workflow_tasks: list[WorkflowTask]


class Command(BaseModel):
    command: str
    params: dict[str, Any] = {}
    duration: int


class WorkflowTask(BaseModel):
    id: str
    resources: list[str]
    after: list[str]
    workflow_steps: list[WorkflowStep]


class WorkflowStep(BaseModel):
    """Either a named_step of its resource, or one command."""

    resource: str
    named_step: str | None = None

    command: str | None = None
    params: dict[str, Any] = {}
    duration: int | None = None


async def run_cmd(
    sila_server_url: str,
    command_identifier: str,
    params: dict,
):
    http = Client(HTTPTransport(http_version=HTTPVersion.HTTP2))
    sila = SiLAServiceClient(
        sila_server_url, protocol=ProtocolType.GRPC, http_client=http
    )

    key = (sila_server_url, command_identifier)
    if key in _SERVICES_CACHE:
        service = _SERVICES_CACHE[key]
    else:
        ids = (
            await sila.get_implemented_features(Get_ImplementedFeatures_Parameters())
        ).ImplementedFeatures

        for i in ids:
            fdl = await sila.get_feature_definition(
                GetFeatureDefinition_Parameters(FeatureIdentifier=String(value=i.value))
            )
            if not fdl.FeatureDefinition:
                continue
            service = feature_service(fdl.FeatureDefinition.value)
            if any(m.name == command_identifier for m in service.methods):
                break
        else:
            raise ValueError(
                f"no feature of {sila_server_url} has {command_identifier}"
            )
        _SERVICES_CACHE[key] = service
    methods = {x.name: x for x in service.methods}

    def info(name, stream=StreamType.UNARY):
        return MethodInfo(
            name=name,
            service_name=service.type_name,
            input=methods[name].input.type,
            output=methods[name].output.type,
            idempotency_level=IdempotencyLevel.UNKNOWN,
            stream_type=stream,
        )

    res = await sila.execute_unary(
        request=message_from_json_value(methods[command_identifier].input.type, params),
        method=info(command_identifier),
    )

    if f"{command_identifier}_Result" not in methods:
        return res
    uuid = res.commandExecutionUUID
    async for s in sila.execute_server_stream(
        request=uuid,
        method=info(f"{command_identifier}_Info", StreamType.SERVER_STREAM),
    ):
        if s.commandStatus >= 2:
            break
    return await sila.execute_unary(
        request=uuid, method=info(f"{command_identifier}_Result")
    )


def _commands(w: WorkflowProtocol, step: WorkflowStep) -> list[Command]:
    if step.named_step is not None:
        return w.named_steps[step.resource][step.named_step]
    assert step.command is not None and step.duration is not None
    return [Command(command=step.command, params=step.params, duration=step.duration)]


def _tasks_to_schedule(protocol: WorkflowProtocol) -> dict[str, int]:
    m = cp_model.CpModel()
    horizon = 0

    for task in protocol.workflow_tasks:
        for step in task.workflow_steps:
            command = _commands(protocol, step)
            horizon += sum(c.duration for c in command)

    start, end, interval = {}, {}, {}
    for t in protocol.workflow_tasks:
        start[t.id] = m.new_int_var(0, horizon, f"{t.id}_start")
        end[t.id] = m.new_int_var(0, horizon, f"{t.id}_end")
        duration = sum(
            c.duration for s in t.workflow_steps for c in _commands(protocol, s)
        )
        interval[t.id] = m.new_interval_var(start[t.id], duration, end[t.id], t.id)

    for t in protocol.workflow_tasks:
        for a in t.after:
            m.add(start[t.id] >= end[a])

    for r in {r for t in protocol.workflow_tasks for r in t.resources}:
        m.add_no_overlap(
            [interval[t.id] for t in protocol.workflow_tasks if r in t.resources]
        )

    makespan = m.new_int_var(0, horizon, "makespan")
    m.add_max_equality(makespan, list(end.values()))
    m.minimize(makespan)

    solver = cp_model.CpSolver()
    solver.solve(m)
    return {t.id: solver.value(start[t.id]) for t in protocol.workflow_tasks}


async def run_workflow(workflow: WorkflowProtocol):
    async def _run_task(task: WorkflowTask, devices: dict[str, str]):
        for step in task.workflow_steps:
            try:
                commands = _commands(workflow, step)
                for command in commands:
                    await run_cmd(
                        devices[step.resource], command.command, command.params
                    )
            except Exception as e:
                logger.error(f"{task.id} failed: {e}")
                raise

    schedule = _tasks_to_schedule(workflow)
    running: dict[str, tuple[asyncio.Task, WorkflowTask]] = {}

    while schedule:
        for a, _ in running.values():
            if a.done() and (e := a.exception()) is not None:
                raise e

        for task_id in sorted(schedule, key=lambda t: schedule[t]):
            task = next(t for t in workflow.workflow_tasks if t.id == task_id)
            busy = {r for a, t in running.values() if not a.done() for r in t.resources}
            waiting = any(
                a not in running or not running[a][0].done() for a in task.after
            )
            if waiting or busy & set(task.resources):
                continue
            running[task_id] = (
                asyncio.create_task(
                    _run_task(task, workflow.resources), eager_start=True
                ),
                task,
            )
            del schedule[task_id]
        await asyncio.sleep(0.1)
    await asyncio.gather(*(a for a, _ in running.values()))

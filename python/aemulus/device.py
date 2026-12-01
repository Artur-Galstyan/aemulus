import abc
from dataclasses import dataclass, field
from typing import ClassVar

from mujoco import MjData, MjModel

from aemulus._rust._native import ModelIdentifier, start_sim_server


@dataclass(frozen=True, kw_only=True)
class Device:
    device_name: str
    mjcf: str

    port: int
    server_url: str

    address: str | None = None
    pos: tuple[float, float, float] | None = None
    named_positions: dict[str, dict[str, float]] = field(default_factory=dict)

    def on_step(self, model: MjModel, data: MjData) -> None:
        pass


@dataclass(frozen=True)
class PredefinedDevice(Device):
    device_id: ClassVar[ModelIdentifier]

    def start_sim_server(self, sim_url: str) -> None:
        if self.address is not None:
            raise ValueError("address is not None, sim mode is disabled")

        start_sim_server(
            self.device_name, self.device_id, sim_url, self.server_url, self.port
        )

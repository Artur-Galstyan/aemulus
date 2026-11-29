from dataclasses import dataclass, field
from typing import ClassVar

from mujoco import MjData, MjModel

from aemulus._rust._native import ModelIdentifier, start_sim_server


@dataclass(frozen=True)
class Device:
    device_name: str
    port: int

    address: str | None = None
    pos: tuple[float, float, float] | None = None

    mjcf: ClassVar[str]
    device_id: ClassVar[ModelIdentifier]
    tool_bodies: ClassVar[frozenset[str]] = frozenset()

    positions: dict[str, dict[str, float]] = field(default_factory=dict)

    def start_sim_server(self) -> None:
        if self.address is not None:
            raise ValueError("address is not None, sim mode is disabled")

        start_sim_server(self.device_name, self.device_id, self.port)

    def on_step(self, model: MjModel, data: MjData) -> None:
        """Hook called on each simulation step.

        Args:
            model: The MuJoCo model being simulated.
            data: The current MuJoCo simulation data for this step.
        """

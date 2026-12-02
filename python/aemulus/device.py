from dataclasses import field
from importlib.resources import files

from mujoco import MjData, MjModel
from pydantic import BaseModel, ConfigDict

from aemulus._rust._native import start_sim_server


class Device(BaseModel):
    model_config = ConfigDict(frozen=True)
    name: str
    server: Server

    named_positions: dict[str, dict[str, float]] = field(default_factory=dict)


class SimulatedDevice(Device):
    mjcf: str
    pos: tuple[float, float, float]

    def on_step(self, model: MjModel, data: MjData) -> None:
        pass


class BuiltinDevice(Device):
    model: str
    pos: tuple[float, float, float]

    def on_step(self, model: MjModel, data: MjData) -> None:
        pass

    def start_sim_server(self, sim_url: str) -> None:
        start_sim_server(
            self.name, self.model, sim_url, self.server.url, self.server.port
        )

    @property
    def mjcf(self) -> str:
        return str(files("aemulus") / f"assets/{self.model}/{self.model}.xml")


class Server(BaseModel):
    model_config = ConfigDict(frozen=True)
    url: str
    port: int

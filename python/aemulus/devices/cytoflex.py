import typing
from dataclasses import dataclass
from importlib.resources import files

from aemulus._rust._native import ModelIdentifier
from aemulus.device import PredefinedDevice


@typing.final
@dataclass(frozen=True)
class CytoFLEX(PredefinedDevice):
    mjcf: str = str(files("aemulus") / "assets/cytoflex/cytoflex.xml")
    device_id = ModelIdentifier.BeckmanCytoflex

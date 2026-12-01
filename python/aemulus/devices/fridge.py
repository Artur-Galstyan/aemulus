import typing
from dataclasses import dataclass
from importlib.resources import files

from aemulus._rust._native import ModelIdentifier
from aemulus.device import PredefinedDevice


@typing.final
@dataclass(frozen=True)
class PlateFridge(PredefinedDevice):
    mjcf: str = str(files("aemulus") / "assets/plate_fridge/plate_fridge.xml")
    device_id = ModelIdentifier.PlateFridge

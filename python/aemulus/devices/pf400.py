import typing
from dataclasses import dataclass
from importlib.resources import files

from aemulus._rust._native import ModelIdentifier
from aemulus.device import PredefinedDevice


@typing.final
@dataclass(frozen=True)
class PF400(PredefinedDevice):
    mjcf: str = str(files("aemulus") / "assets/pf400/pf400.xml")
    device_id = ModelIdentifier.PrecisePf400

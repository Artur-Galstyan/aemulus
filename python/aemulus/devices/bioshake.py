import typing
from dataclasses import dataclass
from importlib.resources import files

from aemulus._rust._native import ModelIdentifier
from aemulus.device import PredefinedDevice


@typing.final
@dataclass(frozen=True)
class BioShake(PredefinedDevice):
    mjcf: str = str(files("aemulus") / "assets/bioshake/bioshake.xml")
    device_id = ModelIdentifier.QInstrumentsBioshake3000Elm

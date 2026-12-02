from typing import TYPE_CHECKING, Annotated, Union

from pydantic import Field

from aemulus.device import BuiltinDevice, Device
from aemulus.devices.bioshake import BioShake
from aemulus.devices.cytoflex import CytoFLEX
from aemulus.devices.fridge import PlateFridge
from aemulus.devices.pf400 import PF400
from aemulus.devices.starlet import STARlet

# These define the supported models out of the box
MODELS: dict[str, type[Device]] = {
    "precise-pf400": PF400,
    "hamilton-starlet": STARlet,
    "q-instruments-bioshake3000-elm": BioShake,
    "beckman-cytoflex": CytoFLEX,
    "plate-fridge": PlateFridge,
}

from aemulus.device import PredefinedDevice
from aemulus.devices.bioshake import BioShake
from aemulus.devices.cytoflex import CytoFLEX
from aemulus.devices.fridge import PlateFridge
from aemulus.devices.pf400 import PF400
from aemulus.devices.starlet import STARlet

# These define the supported models out of the box
MODELS: dict[str, type[PredefinedDevice]] = {
    "precise-pf400": PF400,
    "hamilton-starlet": STARlet,
    "bioshake-3000-elm": BioShake,
    "beckman-cytoflex": CytoFLEX,
    "plate-fridge": PlateFridge,
}

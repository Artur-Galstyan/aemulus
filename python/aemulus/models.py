from aemulus.devices.bioshake import BioShake
from aemulus.devices.pf400 import PF400
from aemulus.devices.starlet import STARlet

MODELS = {
    "precise-pf400": PF400,
    "hamilton-starlet": STARlet,
    "bioshake-3000-elm": BioShake,
}

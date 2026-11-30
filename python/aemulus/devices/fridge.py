import typing
from importlib.resources import files

from aemulus._rust._native import ModelIdentifier
from aemulus.device import Device


@typing.final
class PlateFridge(Device):
    mjcf = str(files("aemulus") / "assets/plate_fridge/plate_fridge.xml")
    device_id = ModelIdentifier.PlateFridge
    tool_bodies = frozenset()

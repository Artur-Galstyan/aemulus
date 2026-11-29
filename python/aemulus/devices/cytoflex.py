import typing
from importlib.resources import files

from aemulus._rust._native import ModelIdentifier
from aemulus.device import Device


@typing.final
class CytoFLEX(Device):
    mjcf = str(files("aemulus") / "assets/cytoflex/cytoflex.xml")
    device_id = ModelIdentifier.BeckmanCytoflex
    tool_bodies = frozenset({"tray"})

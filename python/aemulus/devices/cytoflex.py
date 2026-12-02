import typing

from aemulus.device import BuiltinDevice


@typing.final
class CytoFLEX(BuiltinDevice):
    model: str = "beckman-cytoflex"

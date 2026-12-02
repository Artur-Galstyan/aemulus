import typing

from aemulus.device import BuiltinDevice


@typing.final
class PlateFridge(BuiltinDevice):
    model: str = "plate-fridge"

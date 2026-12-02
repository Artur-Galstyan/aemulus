import typing

from aemulus.device import BuiltinDevice


@typing.final
class PF400(BuiltinDevice):
    model: str = "precise-pf400"

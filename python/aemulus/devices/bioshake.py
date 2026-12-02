import typing

from aemulus.device import BuiltinDevice


@typing.final
class BioShake(BuiltinDevice):
    model: str = "q-instruments-bioshake3000-elm"

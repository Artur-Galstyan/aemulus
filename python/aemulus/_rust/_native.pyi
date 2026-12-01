from typing import ClassVar, final

@final
class ModelIdentifier:
    PrecisePf400: ClassVar[ModelIdentifier]
    QInstrumentsBioshake3000Elm: ClassVar[ModelIdentifier]
    HamiltonStarlet: ClassVar[ModelIdentifier]
    BeckmanCytoflex: ClassVar[ModelIdentifier]
    PlateFridge: ClassVar[ModelIdentifier]

def start_sim_server(
    device_name: str, model: ModelIdentifier, sim_url: str, server_url: str, port: int
) -> None: ...

from dataclasses import dataclass
from pathlib import Path

from aemulus.device import Device
from aemulus.lab import load_lab

lab = load_lab(Path("conveyor.json"))

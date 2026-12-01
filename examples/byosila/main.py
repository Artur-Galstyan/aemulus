from dataclasses import dataclass
from pathlib import Path

import yaml
from aemulus.device import Device
from aemulus.lab import load_lab

lab = load_lab(Path("conveyor.yaml"))

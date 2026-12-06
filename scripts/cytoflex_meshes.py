# /// script
# requires-python = "==3.12.*"
# dependencies = ["build123d"]
# ///
"""Make the Beckman Coulter CytoFLEX meshes. Run: uv run scripts/cytoflex_meshes.py

Shapes are simple and follow the datasheet size (425 x 425 x 340 mm), not vendor CAD.
Units are mm. +x is the front. Each part is drawn in the frame of its MuJoCo body.
The sizes of the drawer slot, the tray, and the sample station are estimates from photos.
"""

from pathlib import Path

from build123d import Align, Axis, Box, Cylinder, Pos, Rot, export_stl, fillet

OUT = Path(__file__).parent.parent / "python/aemulus/assets/beckman-cytoflex/meshes"
BOTTOM = (Align.CENTER, Align.CENTER, Align.MIN)

SIZE = 425
HEIGHT = 340
FEET = 10
FRONT = SIZE / 2

# Plate loader slot in the front, left of the center. These values are also in beckman-cytoflex.xml.
SLOT_Y, SLOT_W = -60, 170
SLOT_Z0, SLOT_Z1 = 20, 90
SLOT_BACK = -100

# Sample station: the open recess on the right of the front.
STATION_Y, STATION_W = 155, 70


def housing():
    part = Pos(0, 0, FEET) * Box(SIZE, SIZE, HEIGHT - FEET, align=BOTTOM)
    part = fillet(part.edges().filter_by(Axis.Z), 12)
    part = fillet(part.edges().group_by(Axis.Z)[-1], 6)
    depth = FRONT - SLOT_BACK + 1
    part -= Pos(FRONT + 1 - depth / 2, SLOT_Y, SLOT_Z0) * Box(
        depth, SLOT_W, SLOT_Z1 - SLOT_Z0, align=BOTTOM
    )
    part -= Pos(FRONT + 1 - 40, STATION_Y, 30) * Box(80, STATION_W, 170, align=BOTTOM)
    for x in (-170, 170):
        for y in (-170, 170):
            part += Pos(x, y, 0) * Cylinder(15, FEET, align=BOTTOM)
    return part


def band():
    # The blue band on the front, left of the sample station.
    return Pos(FRONT, -50, 230) * Box(2, 300, 25, align=BOTTOM)


def tube():
    return Pos(FRONT - 40, STATION_Y, 40) * Cylinder(6, 60, align=BOTTOM)


DOOR = 74  # from the hinge at z = 16 mm to the top of the slot


def tray():
    # Origin: the center of the tray top, where the plate sits. The plate long side is along y.
    floor = Box(110, 160, 6, align=(Align.CENTER, Align.CENTER, Align.MAX))
    # Round stops hold the plate on the tray. A plate that lands on a stop slides off it into place.
    # The middle of the short plate ends stays free for the gripper fingers.
    stops = [Pos(x, 0, 4) * Rot(90, 0, 0) * Cylinder(4, 20) for x in (-47, 47)]
    stops += [
        Pos(x, y, 4) * Rot(0, 90, 0) * Cylinder(4, 10)
        for x in (-30, 30)
        for y in (-68.2, 68.2)
    ]
    return floor + sum(stops[1:], stops[0])


def door():
    # The flap that closes the slot. Origin: the hinge, at the front of the housing, below the slot.
    # It folds down and out, and the open tray is above it.
    return Pos(-2, 0, 0) * Box(4, SLOT_W - 2, DOOR, align=BOTTOM)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for make in (housing, band, tube, tray, door):
        export_stl(
            make(), OUT / f"{make.__name__}.stl", tolerance=0.1, angular_tolerance=0.25
        )
        print(make.__name__)

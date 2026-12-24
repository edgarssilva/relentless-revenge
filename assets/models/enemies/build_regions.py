"""blender -b -t 4 -P assets/models/enemies/build_regions.py"""

import sys
from pathlib import Path
import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from build_enemies import Creature, material, SWATCHES, OUTPUT

REGIONS = [
    ("Reed Hopper", "Echo Conch", "Tide Cantor"),
    ("Furnace Ram", "Cinder Imp", "Anvil Crab"),
    ("Crown Lancer", "Veil Moth", "Royal Rook"),
    ("Chalice Leech", "Thorn Deacon", "Bell Widow"),
    ("Rime Hare", "Shard Lynx", "Tomb Lantern"),
    ("Briar Toad", "Pod Archer", "Bloom Nurse"),
]
SHELL, DARK, BONE, EYE = "Slate", "Charcoal", "Ivory", "Crimson"


def sculpt(name):
    c = Creature()

    def bulb(color, x, y, z, w, d, h):
        c.loft(
            color,
            [
                (z + h * t, x, y, w * r, d * r)
                for t, r in [(-1, 0.47), (-0.38, 1), (0.36, 1), (1, 0.42)]
            ],
        )

    def spike(color, a, b, r):
        x, y, z = a
        u, v, w = b
        rings = [(z, x, y, r, r), (w, u, v, 0.09, 0.09)]
        c.loft(color, sorted(rings), sides=6)

    def band(color, z, w, top, h):
        c.loft(color, [(z, 0, 0, w, w * 0.81), (z + h, 0, 0, top, top * 0.81)])

    low = name in (
        "Reed Hopper",
        "Anvil Crab",
        "Furnace Ram",
        "Shard Lynx",
        "Briar Toad",
    )
    robe = name in (
        "Tide Cantor",
        "Thorn Deacon",
        "Bloom Nurse",
        "Tomb Lantern",
        "Royal Rook",
    )
    z = 4.7 if low else 7
    w = 4.25 if low else 3.25
    bulb(SHELL, 0, 0.4, z - 1, w, 3, z - 1.6)
    bulb(DARK, 0, -1.7, z, w * 0.84, 1.65, 2.1)
    # Continuous brow and bright eyes are deliberately oversized at game scale.
    bulb(BONE, 0, -2.5, z + 1.55, w * 0.94, 1.18, 0.66)
    if name in ("Echo Conch", "Tomb Lantern", "Royal Rook"):
        bulb(EYE, 0, -3.3, z, 1.35, 0.72, 1.45)
        bulb(DARK, 0, -3.98, z, 0.35, 0.21, 1)
    else:
        for s in (-1, 1):
            if name in ("Reed Hopper", "Briar Toad"):
                bulb(SHELL, s * 2.35, -2.1, z + 1.6, 1.6, 1.5, 1.66)
                bulb(EYE, s * 2.35, -3.41, z + 1.76, 0.92, 0.6, 0.98)
            else:
                bulb(EYE, s * 1.22, -3.26, z, 0.79, 0.53, 0.89)
            if name in ("Chalice Leech", "Bell Widow"):
                spike(BONE, (s * 1.1, -3.15, z - 1), (s * 0.75, -4.2, z - 3.5), 0.69)
            if name == "Shard Lynx":
                bulb(BONE, s * 0.72, -3.45, z - 1.1, 0.94, 0.87, 0.7)

    if robe:
        band(SHELL, 0.35, 4.2, 2.3, 5)
        band(BONE, 0.55, 4.28, 4, 0.65)
        bulb(EYE, 0, -2.68, 3.55, 0.76, 0.62, 1.17)
    if name == "Echo Conch":
        for i in range(4):
            bulb(
                BONE if i % 2 else SHELL,
                0,
                1.6,
                6 + i * 1.8,
                4 - i * 0.82,
                3 - i * 0.55,
                1.7,
            )
    elif name == "Royal Rook":
        band(SHELL, 8.7, 3, 4, 1.7)
        for x in (-3.15, 0, 3.15):
            c.loft(BONE, [(10, x, 0, 1.35, 1.82), (12.3, x, 0, 1.35, 1.82)], sides=4)
    elif name in ("Tide Cantor", "Thorn Deacon"):
        band(SHELL, 8.45, 3.55, 0.4, 5.1)
        spike(BONE, (0, -2.5, 8.9), (0, -0.4, 13.7), 0.76)
    elif name == "Chalice Leech":
        band(SHELL, 8.4, 2.25, 4, 3)
        band(BONE, 11.4, 4.2, 4.2, 0.72)
        bulb(EYE, 0, 0, 12, 3.6, 3, 0.65)
    elif name == "Tomb Lantern":
        band(BONE, 9, 4, 0.5, 2)
        spike(EYE, (0, 0, 10), (1, 0, 14), 1.5)
    elif name == "Bell Widow":
        band(SHELL, 3.2, 5.2, 2.7, 6)
        band(BONE, 2.5, 5.25, 5.25, 0.78)
        bulb(EYE, 0, -2, 1.75, 1, 1, 1.35)
    elif name == "Pod Archer":
        bulb(SHELL, 0, 1, 9, 4.3, 3, 3)
        for x in (-2, 0, 2):
            bulb(EYE, x, 0, 11, 0.95, 1, 1.55)
        c.loft(BONE, [(3, 0, 5.8, 0.85, 0.85), (5, 0, 5.8, 1.52, 1.52)], forward=True)
        c.loft(DARK, [(5, 0, 5.8, 1, 1), (5.1, 0, 5.8, 1, 1)], forward=True)
    elif name == "Bloom Nurse":
        for x, y in [(0, 2), (2, 0), (-2, 0), (0, -2)]:
            bulb(BONE, x * 1.52, y * 1.52, 10, 1.93, 1.93, 1.45)
        bulb(EYE, 0, 0, 11.2, 1.85, 1.85, 1.6)
    elif name == "Crown Lancer":
        spike(BONE, (0, 0, 9), (0, 1, 13), 2)
        bulb(EYE, 0, 1.5, 11, 1, 2.1, 1)
        bulb(BONE, 4.3, -1, 5.5, 0.48, 0.48, 5.5)
        spike(EYE, (4.3, -1, 10), (4.3, -1, 14), 1.3)
    for s in (-1, 1):
        x = lambda a: a * s
        c.part(s)
        if not robe:
            for y in [-1.5, 1.6] if low else [0]:
                bulb(DARK, x(w * 0.66), y, 1.55, 1.45, 1.5, 1.55)
                bulb(BONE, x(w * 0.7), y - 1, 0.61, 1.38, 1.36, 0.6)
        if name in ("Anvil Crab", "Bell Widow"):
            for y in (-1, 1.6):
                spike(DARK, (x(4), y, 4), (x(6), y - 1, 0), 1.32)
        if name == "Bell Widow":
            for y in (-2, 1.5):
                c.loft(
                    DARK,
                    [
                        (0, x(7.5), y - 1, 0.12, 0.12),
                        (5.5, x(6), y, 0.88, 0.86),
                        (6, x(5.5), y, 0.68, 0.67),
                    ],
                    sides=6,
                )
                spike(BONE, (x(6), y, 5.5), (x(3), y, 3), 1)
        elif name == "Anvil Crab":
            bulb(SHELL, x(5), -2, 4, 2, 2, 2)
            spike(BONE, (x(5.5), -2, 5), (x(6), -3, 8), 1.2)
            band_width = 1.65
            bulb(DARK, x(1.7), 1, 7, band_width, 2, 1.5)
        elif name == "Furnace Ram":
            c.loft(
                BONE,
                [
                    (4, x(4), -1, 1.3, 1.3),
                    (7, x(5), 0, 1.55, 1.55),
                    (9, x(4), 1, 1, 1),
                    (9.7, x(2), 1, 0.25, 0.25),
                ],
            )
            spike(EYE, (x(1.5), 1, 7), (x(2), 2, 11), 1.25)
        elif name in ("Reed Hopper", "Briar Toad"):
            bulb(SHELL, x(4), 1, 3, 2, 2.35, 2.95)
            if name == "Reed Hopper":
                spike(BONE, (x(3), 1, 6), (x(5), 3, 10), 1)
            else:
                for y, h in [(-1, 8), (1, 10), (3, 8)]:
                    spike(BONE, (x(2), y, 6), (x(3), y, h), 1.25)
        elif name in ("Rime Hare", "Shard Lynx", "Cinder Imp"):
            h = {"Rime Hare": 15, "Shard Lynx": 10, "Cinder Imp": 12}[name]
            c.loft(
                SHELL,
                [
                    (z + 1, x(2), 0, 1, 1),
                    (h - 2, x(3.55), 0.6, 1.48, 1),
                    (h, x(4), 0.9, 0.13, 0.14),
                ],
            )
            spike(BONE, (x(1.7), -2.9, z - 1), (x(2), -3, z - 3), 0.65)
            if name == "Shard Lynx":
                spike(BONE, (x(3), 0, 4), (x(6), 1, 7), 1.35)
        elif name == "Veil Moth":
            for height, tip in [(8, 13), (6, 2)]:
                c.fin(
                    SHELL,
                    [
                        (1, 0, 6),
                        (5, 1, tip),
                        (9, 1, tip),
                        (8, 1, height),
                        (4, 0, height - 1),
                    ],
                    s,
                )
                bulb(BONE, x(6.5), 0.55, (tip + height) * 0.5, 1.25, 1, 1.28)
            spike(BONE, (x(1), 0, 8), (x(3), 0, 12), 0.55)
        elif name == "Thorn Deacon":
            for i in range(3):
                spike(BONE, (x(3), 0, 4 + i), (x(6 - i), 0, 6 + 2 * i), 0.9)
        else:
            bulb(SHELL, x(3.55), 0, 4.85, 1.18, 1.7, 1.97)
            bulb(BONE, x(3.7), -0.55, 3.4, 0.95, 1.2, 0.88)
            if name == "Tide Cantor":
                spike(BONE, (x(3), 0, 5), (x(6), 0, 10), 1.4)
    return c


def export():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.filepaths.save_version = 0
    mats = {k: material(k, v) for k, v in SWATCHES.items()}
    for row, group in enumerate(REGIONS):
        for col, name in enumerate(group):
            c = sculpt(name)
            obj = c.create(name, mats)
            obj.shape_key_add(name="Basis")
            for pose, step in [("Breath", 0), ("Left", -1), ("Right", 1), ("Cast", 2)]:
                key = obj.shape_key_add(name=pose)
                for i, p in enumerate(key.data):
                    x, y, z = p.co
                    side = 0 if i < c.parts[-1] else (-1 if i < c.parts[1] else 1)
                    if step == 2:
                        p.co = (x * 1.16, y * 1.1, z * 0.73)
                    elif step:
                        swing = step * side
                        p.co = (
                            x + 0.055 * z * step,
                            y + swing * 0.95,
                            z + 0.38 + max(0, swing) * 0.8,
                        )
                    else:
                        p.co = (x * 1.045, y, z * 1.07)
            bpy.ops.object.select_all(action="DESELECT")
            obj.select_set(True)
            bpy.context.view_layer.objects.active = obj
            filename = name.lower().replace(" ", "_")
            bpy.ops.export_scene.gltf(
                filepath=str(OUTPUT / f"{filename}.glb"),
                use_selection=True,
                export_texcoords=False,
                export_morph=True,
                export_try_sparse_sk=False,
                export_try_omit_sparse_sk=False,
                export_animations=False,
            )
            obj.location = ((col - 1) * 21, (2.5 - row) * 22, 0)
    for screen in bpy.data.screens:
        for area in screen.areas:
            if area.type == "VIEW_3D":
                space = area.spaces.active
                space.shading.color_type = "MATERIAL"
                space.overlay.show_overlays = False
                view = space.region_3d
                view.view_perspective = "ORTHO"
                view.view_rotation = Vector((0, -1, 0.95)).to_track_quat("Z", "Y")
                view.view_distance = 145
    bpy.ops.wm.save_as_mainfile(filepath=str(OUTPUT / "regional_kit.blend"))


if __name__ == "__main__":
    export()

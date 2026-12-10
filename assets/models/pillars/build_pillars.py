"""Rebuild the editable kit and its game meshes.

blender --background --python assets/models/pillars/build_pillars.py
"""

from math import cos, radians, sin
from pathlib import Path

import bpy
from mathutils import Vector

OUTPUT = Path(__file__).resolve().parent


class PillarMesh:
    def __init__(self):
        self.vertices = []
        self.faces = []

    def masonry(self, profile, *, offset=(0, 0), angle=0, fracture=None):
        """Add a closed chamfered square with optional uneven top heights."""
        first = len(self.vertices)
        rotation = radians(angle)
        c, s = cos(rotation), sin(rotation)
        for level, (z, half_width, chamfer) in enumerate(profile):
            a, b = half_width, half_width - chamfer
            corners = [(b, -a), (a, -b), (a, b), (b, a),
                       (-b, a), (-a, b), (-a, -b), (-b, -a)]
            for index, (x, y) in enumerate(corners):
                rise = fracture[index] if fracture and level == len(profile) - 1 else 0
                self.vertices.append((offset[0] + c * x - s * y,
                                      offset[1] + s * x + c * y, z + rise))

        self.faces.append(tuple(reversed(range(first, first + 8))))
        for lower in range(first, len(self.vertices) - 8, 8):
            for corner in range(8):
                here = lower + corner
                next_corner = lower + (corner + 1) % 8
                self.faces.append((here, next_corner, next_corner + 8, here + 8))

        upper = len(self.vertices) - 8
        if fracture:
            # Fold the break into two broad ridges around a recessed interior.
            middle = len(self.vertices)
            self.vertices.append((*offset, profile[-1][0] - 0.65))
            for corner in range(8):
                self.faces.append((upper + corner, upper + (corner + 1) % 8, middle))
        else:
            self.faces.append(tuple(range(upper, upper + 8)))

    def create(self, name, stone):
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(self.vertices, [], self.faces)
        mesh.update()
        mesh.materials.append(stone)
        obj = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(obj)
        return obj


PLINTH = [
    (0, 3.45, 0.62), (0.50, 3.8, 0.75), (1.45, 3.8, 0.75),
    (2.05, 2.8, 0.52), (2.65, 2.8, 0.52), (3.15, 2.35, 0.52),
    (3.15, 2.15, 0.60),
]


def intact():
    pillar = PillarMesh()
    pillar.masonry(PLINTH + [
        (3.65, 2.35, 0.72), (19.8, 1.87, 0.60), (20.45, 2.3, 0.60),
        (20.45, 2.5, 0.62), (21.35, 2.5, 0.62), (22.2, 3.55, 0.78),
        (23.3, 3.55, 0.78), (23.85, 3.2, 0.68),
    ])
    return pillar


def fractured():
    pillar = PillarMesh()
    pillar.masonry(PLINTH + [(3.65, 2.35, 0.72), (12.6, 2.10, 0.66)],
                   fracture=(0.45, -1.45, -2.05, -0.55, 2.15, 2.9, 0.65, -0.50))
    pillar.masonry([(0, 0.84, 0.28), (1.65, 0.69, 0.29)], offset=(3.45, -3.2),
                   angle=24, fracture=(0.15, -0.45, -0.55, -0.3, 0.1, 0.35, 0.45, 0.35))
    return pillar


def stump():
    pillar = PillarMesh()
    pillar.masonry(PLINTH + [(4.2, 2.07, 0.65)],
                   fracture=(-0.16, -0.55, 0.1, 1.55, 2.2, 1.1, 0.55, 0.0))
    pillar.masonry([(0, 1.0, 0.36), (1.9, 0.82, 0.33)], offset=(3.45, -3.28),
                   angle=-23, fracture=(-0.2, -0.6, -0.25, 0.55, 0.65, 0.2, 0.35, 0.25))
    pillar.masonry([(0, 0.60, 0.27), (0.95, 0.49, 0.20)], offset=(-0.65, -4.25),
                   angle=16, fracture=(0.0, -0.3, -0.15, 0.1, 0.2, 0.3, 0.1, -0.1))
    return pillar


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.filepaths.save_version = 0
    stone = bpy.data.materials.new("Weathered sandstone")
    stone.diffuse_color = (0.36, 0.16, 0.13, 1.0)
    stone.roughness = 0.95

    variants = [
        ("Pillar Intact", "pillar_intact", intact()),
        ("Pillar Fractured", "pillar_fractured", fractured()),
        ("Pillar Stump", "pillar_stump", stump()),
    ]
    for index, (name, filename, pillar) in enumerate(variants):
        bpy.ops.object.select_all(action="DESELECT")
        obj = pillar.create(name, stone)
        bpy.context.view_layer.objects.active = obj
        obj.select_set(True)
        bpy.ops.export_scene.gltf(
            filepath=str(OUTPUT / f"{filename}.glb"),
            export_format="GLB",
            use_selection=True,
            export_yup=True,
            export_texcoords=False,
            export_normals=True,
        )
        obj.location.x = (index - 1) * 13

    bpy.ops.object.select_all(action="DESELECT")
    for screen in bpy.data.screens:
        for area in screen.areas:
            if area.type == "VIEW_3D":
                view = area.spaces.active.region_3d
                view.view_perspective = "ORTHO"
                view.view_rotation = Vector((0.55, -1, 0.65)).to_track_quat("Z", "Y")
                view.view_location = (0, 0, 9)
                view.view_distance = 42

    bpy.ops.wm.save_as_mainfile(filepath=str(OUTPUT / "pillars.blend"))


if __name__ == "__main__":
    main()

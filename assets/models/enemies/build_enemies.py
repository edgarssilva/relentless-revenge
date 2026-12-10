"""Rebuild the editable enemy kit and its game meshes.

blender --background --python assets/models/enemies/build_enemies.py
"""

from math import cos, sin, tau
from pathlib import Path

import bpy
from mathutils import Vector

OUTPUT = Path(__file__).resolve().parent
SWATCHES = {
    "Rust": 0x774547,
    "Charcoal": 0x383E50,
    "Ivory": 0xA2ACB0,
    "Violet": 0x8055AD,
    "Moss": 0x578655,
    "Crimson": 0xEA3B42,
}


class Creature:
    def __init__(self):
        self.vertices = []
        self.faces = []
        self.colors = []

    def face(self, indices, color):
        self.faces.append(tuple(indices))
        self.colors.append(color)

    def loft(self, color, rings, *, forward=False, sides=8):
        """Join elliptical sections along +Z, or along -Y for facial features."""
        first = len(self.vertices)
        for height, x, y, radius_x, radius_y in rings:
            for index in range(sides):
                angle = tau * (index + 0.5) / sides
                point = (x + radius_x * cos(angle), y + radius_y * sin(angle), height)
                if forward:
                    point = (point[0], -point[2], point[1])
                self.vertices.append(point)
        self.face(reversed(range(first, first + sides)), color)
        for lower in range(first, len(self.vertices) - sides, sides):
            for corner in range(sides):
                here = lower + corner
                following = lower + (corner + 1) % sides
                self.face((here, following, following + sides, here + sides), color)
        self.face(range(len(self.vertices) - sides, len(self.vertices)), color)

    def fin(self, color, outline, side):
        """Fold a wing or limb around a single ridge."""
        first = len(self.vertices)
        points = [Vector((x * side, y, z)) for x, y, z in outline]
        if side > 0:
            points.reverse()
        self.vertices.extend(points)
        center = sum(points, Vector()) / len(points)
        raised = len(self.vertices)
        self.vertices.extend([center + Vector((0, -0.65, 0)), center + Vector((0, 0.4, 0))])
        for corner in range(len(points)):
            here = first + corner
            following = first + (corner + 1) % len(points)
            self.face((here, following, raised), color)
            self.face((following, here, raised + 1), color)

    def create(self, name, materials):
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(self.vertices, [], self.faces)
        mesh.update()
        for color in dict.fromkeys(self.colors):
            mesh.materials.append(materials[color])
        for face, color in zip(mesh.polygons, self.colors):
            face.material_index = mesh.materials.find(color)
        obj = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(obj)
        return obj


def maw():
    body = Creature()
    body.loft("Rust", [
        (0.25, 0, 0.3, 2.85, 2.25), (2.0, 0, 0.45, 4.35, 3.20),
        (4.8, 0, 0.35, 4.35, 3.35), (7.2, 0, 0.9, 2.60, 2.45),
        (7.85, 0, 1.10, 1.25, 1.15),
    ])
    for side in (-1, 1):
        for y in (-1.6, 1.30):
            body.loft("Rust", [
                (0.0, side * 4.15, y - 0.5, 1.08, 0.87),
                (1.0, side * 4.2, y - 0.4, 1.13, 0.93),
                (2.65, side * 3.15, y, 0.94, 0.8),
            ], sides=6)
        body.loft("Charcoal", [
            (5.4, side * 1.85, 1.1, 0.69, 0.74),
            (7.42, side * 2.47, 1.45, 0.52, 0.53),
            (8.58, side * 2.94, 1.84, 0.12, 0.14),
        ], sides=6)
    body.loft("Crimson", [
        (2.32, 0, 3.92, 3.33, 2.09), (3.53, 0, 3.88, 3.21, 1.93),
    ], forward=True)
    body.loft("Charcoal", [
        (3.60, 0, 3.89, 2.68, 1.48), (3.77, 0, 3.88, 2.56, 1.33),
    ], forward=True)
    for x, z, point in [(-1.6, 5.12, 3.82), (0, 5.22, 4.27), (1.6, 5.07, 3.77)]:
        body.loft("Ivory", [
            (point, x, -3.88, 0.09, 0.13), (z, x, -3.83, 0.49, 0.34),
        ], sides=6)
    for x in (-1.06, 1.08):
        body.loft("Ivory", [
            (2.60, x, -3.78, 0.38, 0.31), (3.60, x, -3.88, 0.09, 0.09),
        ], sides=6)
    return body


def eye():
    body = Creature()
    body.loft("Violet", [
        (-2.80, 0, 6.55, 1.85, 1.65), (-1.44, 0, 6.55, 3.35, 3.10),
        (0.62, 0, 6.65, 3.88, 3.50), (2.65, 0, 6.68, 3.05, 2.70),
    ], forward=True)
    body.loft("Ivory", [
        (2.46, 0, 6.46, 2.76, 2.24), (3.16, 0, 6.48, 2.23, 1.79),
    ], forward=True)
    body.loft("Crimson", [
        (3.12, 0, 6.5, 1.42, 1.32), (3.38, 0, 6.51, 1.32, 1.22),
    ], forward=True)
    body.loft("Charcoal", [
        (3.36, 0, 6.51, 0.51, 1.03), (3.48, 0, 6.51, 0.40, 0.98),
    ], forward=True, sides=6)
    for side in (-1, 1):
        body.fin("Violet", [(2.6, 0, 7.8), (6.70, 0.85, 9.10), (5.65, -0.20, 6.2),
                             (4.52, 0.44, 6.85), (3.15, -0.32, 5.05)], side)
        body.loft("Charcoal", [
            (7.46, side * 1.94, 0.60, 0.93, 1.20),
            (9.74, side * 2.49, 1.29, 0.70, 0.79),
            (10.91, side * 3.15, 2.02, 0.10, 0.16),
        ], sides=6)
    return body


def mushroom():
    body = Creature()
    body.loft("Ivory", [
        (0.02, 0, 0, 2.26, 1.75), (0.82, 0, 0.05, 2.63, 2.00),
        (2.58, 0, 0.24, 2.1, 1.74), (5.32, 0, 0.28, 1.56, 1.38),
    ])
    body.loft("Charcoal", [
        (4.57, 0, 0, 3.03, 2.9), (5.45, 0, 0, 4.0, 3.68),
    ])
    body.loft("Moss", [
        (5.30, 0, 0, 4.0, 3.68), (6.12, 0, 0, 4.48, 4.10),
        (8.14, 0, 0.24, 3.70, 3.32), (9.81, -0.53, 0.52, 2.03, 1.8),
        (10.39, -0.63, 0.62, 0.79, 0.78),
    ])
    for x, y, z, size in [(-2.2, -1.6, 7.85, 0.95), (1.71, -1.14, 8.7, 0.74),
                          (0.27, 1.45, 9.55, 0.74)]:
        body.loft("Ivory", [(z - 0.50, x, y, size, size),
                            (z + 0.26, x, y, size * 0.8, size * 0.82)], sides=6)
    for x in (-0.85, 0.85):
        body.loft("Charcoal", [(1.48, x, 3.1, 0.49, 0.65),
                               (1.91, x, 3.1, 0.45, 0.60)], forward=True, sides=6)
    return body


def material(name, hex_color):
    def linear(channel):
        srgb = channel / 255
        return srgb / 12.92 if srgb < 0.04045 else ((srgb + 0.055) / 1.055) ** 2.4

    stone = bpy.data.materials.new(name)
    color = tuple(linear((hex_color >> shift) & 255) for shift in (16, 8, 0)) + (1.0,)
    stone.diffuse_color = color
    surface = stone.node_tree.nodes.get("Principled BSDF")
    surface.inputs["Base Color"].default_value = color
    surface.inputs["Roughness"].default_value = 0.88
    return stone


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.filepaths.save_version = 0
    materials = {name: material(name, hex_color) for name, hex_color in SWATCHES.items()}
    for index, (name, filename, model) in enumerate([
        ("Maw Crawler", "maw_crawler", maw()),
        ("Flying Eye", "flying_eye", eye()),
        ("Sporeling", "sporeling", mushroom()),
    ]):
        bpy.ops.object.select_all(action="DESELECT")
        obj = model.create(name, materials)
        bpy.context.view_layer.objects.active = obj
        obj.select_set(True)
        bpy.ops.export_scene.gltf(
            filepath=str(OUTPUT / f"{filename}.glb"),
            export_format="GLB",
            use_selection=True,
            export_yup=True,
            export_texcoords=False,
        )
        obj.location.x = (index - 1) * 15

    bpy.ops.object.select_all(action="DESELECT")
    for screen in bpy.data.screens:
        for area in screen.areas:
            if area.type == "VIEW_3D":
                space = area.spaces.active
                space.shading.color_type = "MATERIAL"
                space.overlay.show_overlays = False
                view = space.region_3d
                view.view_perspective = "ORTHO"
                view.view_rotation = Vector((0.15, -1, 0.65)).to_track_quat("Z", "Y")
                view.view_location = (0, 0, 5)
                view.view_distance = 43
    bpy.ops.wm.save_as_mainfile(filepath=str(OUTPUT / "enemy_kit.blend"))


if __name__ == "__main__":
    main()

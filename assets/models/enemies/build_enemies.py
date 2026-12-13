"""Rebuild the editable enemy kit and its game meshes.

blender --background --python assets/models/enemies/build_enemies.py
"""

from math import cos, sin, tau
from pathlib import Path

import bpy
from mathutils import Vector

OUTPUT = Path(__file__).resolve().parent
SWATCHES = {
    "Slate": 0x626E80,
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
        self.parts = {}

    def part(self, name):
        self.parts[name] = len(self.vertices)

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
    body.part("body")
    body.loft("Rust", [
        (0.25, 0, 0.3, 2.85, 2.25), (2.0, 0, 0.45, 4.35, 3.20),
        (4.8, 0, 0.35, 4.35, 3.35), (7.2, 0, 0.9, 2.60, 2.45),
        (7.85, 0, 1.10, 1.25, 1.15),
    ])
    for side in (-1, 1):
        for y in (-1.6, 1.30):
            body.part(("leg", side, y))
            body.loft("Rust", [
                (0.0, side * 4.15, y - 0.5, 1.08, 0.87),
                (1.0, side * 4.2, y - 0.4, 1.13, 0.93),
                (2.65, side * 3.15, y, 0.94, 0.8),
            ], sides=6)
            for toe in (-0.42, 0.42):
                x = side * 4.15 + toe
                body.loft("Ivory", [(0, x, y - 1.65, 0.16, 0.32),
                                    (0.66, x, y - 1.04, 0.43, 0.55)], sides=5)
        body.part(("horn", side))
        body.loft("Charcoal", [
            (5.4, side * 1.85, 1.1, 0.69, 0.74),
            (7.42, side * 2.47, 1.45, 0.52, 0.53),
            (8.58, side * 2.94, 1.84, 0.12, 0.14),
        ], sides=6)
        # Slanted sockets above the maw, visible from the game camera.
        x = side * 1.53
        body.loft("Charcoal", [(1.52, x, 5.96, 1.3, 1.17),
                               (2.78, x, 6.03, 1.13, 0.87)], forward=True)
        body.loft("Crimson", [(2.72, x, 6.15, 0.81, 0.61),
                              (3.03, x, 6.15, 0.69, 0.54)], forward=True)
        body.loft("Ivory", [(3, x - side * 0.2, 6.3, 0.23, 0.24),
                            (3.1, x - side * 0.2, 6.3, 0.18, 0.19)], forward=True)
    body.part("mouth")
    body.loft("Crimson", [
        (2.32, 0, 3.92, 3.33, 2.09), (3.53, 0, 3.88, 3.21, 1.93),
    ], forward=True)
    body.loft("Charcoal", [
        (3.60, 0, 3.89, 2.68, 1.48), (3.77, 0, 3.88, 2.56, 1.33),
    ], forward=True)
    body.part("fangs")
    for x, z, point in [(-1.6, 5.12, 3.82), (0, 5.22, 4.27), (1.6, 5.07, 3.77)]:
        body.loft("Ivory", [
            (point, x, -3.88, 0.09, 0.13), (z, x, -3.83, 0.49, 0.34),
        ], sides=6)
    body.part("jaw")
    for x in (-1.06, 1.08):
        body.loft("Ivory", [
            (2.60, x, -3.78, 0.38, 0.31), (3.60, x, -3.88, 0.09, 0.09),
        ], sides=6)
    return body


def eye():
    body = Creature()
    body.part("body")
    body.loft("Violet", [
        (-2.80, 0, 6.55, 1.85, 1.65), (-1.44, 0, 6.55, 3.35, 3.10),
        (0.62, 0, 6.65, 3.88, 3.50), (2.65, 0, 6.68, 3.05, 2.70),
    ], forward=True)
    body.part("iris")
    body.loft("Ivory", [
        (2.46, 0, 6.46, 2.76, 2.24), (3.16, 0, 6.48, 2.23, 1.79),
    ], forward=True)
    body.loft("Crimson", [
        (3.12, 0, 6.5, 1.42, 1.32), (3.38, 0, 6.51, 1.32, 1.22),
    ], forward=True)
    body.loft("Charcoal", [
        (3.36, 0, 6.51, 0.51, 1.03), (3.48, 0, 6.51, 0.40, 0.98),
    ], forward=True, sides=6)
    body.loft("Ivory", [(3.41, -0.56, 7.12, 0.4, 0.38),
                        (3.56, -0.56, 7.12, 0.32, 0.32)], forward=True)
    for side in (-1, 1):
        body.part(("wing", side))
        body.fin("Violet", [(2.6, 0, 7.8), (5.2, 0.3, 9.4), (7.8, 1.5, 9.75),
                             (6.1, 0.55, 7.6), (6.45, 1.25, 5.42),
                             (4.75, 0.25, 6.45), (3.15, -0.32, 5.05)], side)
        body.fin("Charcoal", [(2.6, -0.2, 7.8), (5.2, 0, 9.75), (7.9, 1.5, 9.8),
                               (5.25, -0.15, 8.84), (3.0, -0.18, 7.0)], side)
        body.part(("horn", side))
        body.loft("Charcoal", [
            (7.46, side * 1.94, 0.60, 0.93, 1.20),
            (9.74, side * 2.49, 1.29, 0.70, 0.79),
            (10.91, side * 3.15, 2.02, 0.10, 0.16),
        ], sides=6)
    return body


def mushroom():
    body = Creature()
    body.part("body")
    body.loft("Ivory", [
        (0.82, 0, 0, 1.88, 1.55), (1.52, 0, 0.05, 2.53, 2.00),
        (2.58, 0, 0.24, 2.1, 1.74), (5.32, 0, 0.28, 1.56, 1.38),
    ])
    body.part("cap")
    body.loft("Charcoal", [
        (4.57, 0, 0, 3.03, 2.9), (5.45, 0, 0, 4.0, 3.68),
    ])
    body.loft("Moss", [
        (5.30, 0, 0, 4.0, 3.68), (6.12, 0, 0, 4.48, 4.10),
        (8.14, 0, 0.24, 3.70, 3.32), (9.81, -0.53, 0.52, 2.03, 1.8),
        (10.39, -0.63, 0.62, 0.79, 0.78),
    ])
    for x, y, z, size in [(-2.35, -1.85, 7.99, 1.04), (1.79, -1.46, 8.82, 0.89),
                          (0.27, 1.61, 9.55, 0.85), (0.22, -2.96, 7.44, 0.63)]:
        body.loft("Ivory", [(z - 0.50, x, y, size, size),
                            (z + 0.26, x, y, size * 0.8, size * 0.82)], sides=6)
    # A pair of new shoots leans out of the crown.
    for side in (-1, 1):
        body.loft("Moss", [(9.9, -0.55, 0.5, 0.32, 0.28),
                           (10.84, -0.55 + side * 0.82, 0.6, 0.7, 0.48),
                           (11.4 + side * 0.42, -0.55 + side * 1.62, 0.7, 0.1, 0.1)], sides=5)
    for side in (-1, 1):
        body.part(("foot", side))
        body.loft("Charcoal", [(0, side * 1.22, -0.52, 1.06, 1.42),
                               (0.66, side * 1.27, -0.52, 1.23, 1.46),
                               (1.47, side * 1.02, 0, 0.8, 0.89)], sides=6)
        body.part(("arm", side))
        body.loft("Ivory", [(1.62, side * 2.95, -0.76, 0.22, 0.34),
                            (2.42, side * 2.75, -0.54, 0.72, 0.76),
                            (3.44, side * 1.7, 0, 0.72, 0.58)], sides=6)
    body.part("eyes")
    for x in (-0.85, 0.85):
        body.loft("Charcoal", [(1.48, x, 3.1, 0.49, 0.65),
                               (1.91, x, 3.1, 0.45, 0.60)], forward=True, sides=6)
    return body


def gargoyle():
    stone = Creature()
    stone.part("plinth")
    stone.loft("Slate", [(0, 0, 0, 5, 4), (1, 0, 0, 5, 4), (1.6, 0, 0, 4, 3.2)])
    stone.part("torso")
    stone.loft("Charcoal", [(1.2, 0, 0, 3, 2.4), (4, 0, 0.4, 2.6, 2.3),
                            (6.2, 0, 0.4, 4, 3), (7.4, 0, 0, 2, 2)])
    for side in (-1, 1):
        stone.loft("Slate", [(1.3, side * 2.6, -1.6, 1.24, 1.3),
                             (2.5, side * 2.6, -1.4, 1.18, 1.1),
                             (5.8, side * 3, 0, 1, 1.3)], sides=6)
        for toe in [2.05, 2.98]:
            stone.loft("Ivory", [(1.2, side * toe, -3, 0.25, 0.34),
                                 (2.2, side * toe, -2.3, 0.48, 0.44)], sides=5)
        stone.part(("wing", side))
        stone.fin("Slate", [(2.1, 1, 6), (3.7, 1.6, 10.1), (6.8, 2, 12.2),
                            (6.3, 2, 7.5), (5.2, 1, 3), (3.6, 1, 5)], side)
        stone.fin("Moss", [(3.3, 1, 9.2), (6.8, 1.8, 12.3),
                           (5.7, 1.55, 10), (4.1, 1.4, 8.6)], side)
        stone.part(("shoulder", side))
    stone.part("head")
    stone.loft("Slate", [(5.4, 0, -1, 2.3, 2), (7.3, 0, -1.4, 3.2, 2.65),
                         (9.1, 0, -1, 2.88, 2.4), (9.7, 0, -0.5, 1.5, 1.7)])
    for side in (-1, 1):
        stone.loft("Charcoal", [(8.2, side * 1.76, 0, 1.03, 1.2),
                                (10.4, side * 2.4, -0.13, 0.67, 0.8),
                                (11.7, side * 2.2, -0.94, 0.1, 0.1)], sides=5)
        stone.fin("Charcoal", [(0.15, -3.72, 7.7), (2.6, -3.23, 8.84),
                               (2, -3.8, 7), (0.8, -4, 6.8)], side)
        stone.fin("Crimson", [(0.48, -4.18, 7.55), (2.1, -3.86, 8.15),
                              (1.48, -4.12, 7.14)], side)
    stone.loft("Charcoal", [(3.4, 0, 6.3, 1.8, 1), (4.6, 0, 6.2, 1.5, 0.82)], forward=True)
    for x in (-1, 1):
        stone.loft("Ivory", [(5.65, x, -4.66, 0.11, 0.14),
                             (6.72, x, -4.56, 0.38, 0.4)], sides=5)
    return stone


def demon_slime():
    slime = Creature()
    slime.part("gel")
    slime.loft("Violet", [(0, 0, 0, 10, 9), (2, 0, 0, 12, 11),
                          (8, 0, 0, 10.6, 9.8), (13, 0, 0.6, 8, 7.5),
                          (15, 0, 0.8, 5, 5)], sides=16)
    for i in range(9):
        a = i * tau / 9
        x, y = 10 * sin(a), -9 * cos(a)
        slime.loft("Violet", [(0, x, y, 2.7, 2.7), (1.6, x, y, 3.1, 3.1),
                              (4.3 + i % 3, x * 0.83, y * 0.83, 2, 2)])
    slime.part("mask")
    for side in (-1, 1):
        slime.fin("Charcoal", [(0.5, -10, 9.1), (7.8, -6.9, 12),
                               (6.9, -8.6, 7.8), (3.1, -10.2, 6.9)], side)
        slime.fin("Crimson", [(1.6, -10.4, 8.9), (6.9, -8.48, 10.6),
                              (5.5, -9.49, 8), (3.2, -10.45, 7.7)], side)
        slime.loft("Ivory", [(7.6, side * 4, -10.61, 0.14, 0.2),
                             (9.6, side * 4, -10.13, 0.59, 0.5)], sides=5)
    slime.loft("Charcoal", [(9.3, 0, 5.3, 4.1, 2.3),
                            (11.1, 0, 5.1, 3.7, 1.75)], forward=True)
    for x in (-2.4, 2.4):
        slime.loft("Ivory", [(4.35, x, -11.42, 0.1, 0.1),
                             (6.5, x, -11.1, 0.8, 0.7)], sides=5)
    # The iron lip and rusted shoulder of a bell, split down the front.
    slime.part("bell")
    slime.loft("Charcoal", [(11.8, 0, 0, 9.55, 8.7), (12.8, 0, 0, 9.55, 8.7),
                            (14, 0, 0, 7.55, 7)], sides=12)
    slime.loft("Rust", [(12.8, 0, 0, 9.1, 8.4), (15, 0, 0, 7, 6.6),
                        (18, 0, 0, 6.6, 5.8), (19.55, 0, 0, 4.7, 4.2)], sides=12)
    slime.loft("Charcoal", [(17.25, 0, 0, 7, 6.25), (18.2, 0, 0, 7, 6.25)], sides=12)
    for side in (-1, 1):
        slime.loft("Charcoal", [(13, side * 6, 0, 2.3, 2.1),
                                (16, side * 9.15, 0.5, 1.8, 1.7),
                                (19, side * 10, 0.75, 1.15, 1.25),
                                (21.5, side * 9, 0, 0.1, 0.1)], sides=6)
        slime.loft("Rust", [(19, side * 1.8, 0, 1, 1.2),
                            (21.5, side * 1.8, 0, 1, 1.2),
                            (22.75, side * 0.75, 0, 1.24, 1.22)], sides=6)
    slime.loft("Charcoal", [(12.4, 0, -8.36, 1, 0.48), (15, 1.2, -6.72, 0.64, 0.45),
                            (16.1, -0.25, -6.38, 0.51, 0.42), (19.3, 0.55, -4.83, 0.2, 0.4)], sides=5)
    return slime


def cast(part, p, release):
    x, y, z = p
    if isinstance(part, tuple) and part[0] == "wing":
        t = (z - 6) / 6
        if release:
            # Swing the stone slab around its root without flattening it.
            angle = 0.79
            dx, dz = abs(x) - 2.8, z - 6.0
            return (part[1] * (2.8 + dx * cos(angle) + dz * sin(angle)),
                    y - 1.7 * t, 6 - dx * sin(angle) + dz * cos(angle))
        return x + part[1] * t, y + 2 * t, z + 1.7 * t
    if part == "head":
        return x, y - 0.73 if release else y, z - 1.25 if release else z + 0.86
    return p


def slime_pose(part, p, height, width):
    x, y, z = p
    if part == "bell":
        return x, y, z + 12 * (height - 1)
    if part == "mask":
        return x, y * width, z + 7 * (height - 1)
    scale = 1 + (width - 1) * min(1, max(0, (14 - z) / 6))
    return x * scale, y * scale, z * height


def ground_step(part, point, side):
    x, y, z = point
    if isinstance(part, tuple):
        limb, sign, *rest = part
        if limb == "leg":
            # Diagonal pairs lift together, with the shoulder planted.
            stride = sign * side * (1 if rest[0] < 0 else -1)
            blend = max(0, 1 - z / 2.65)
            return x, y - stride * blend, z + max(stride, 0) * blend
        if limb == "foot":
            return x, y - sign * side * 0.96, z + max(sign * side, 0) * 0.83
        if limb == "arm":
            y += sign * side * (3.44 - z) * 0.67
    if part == "cap":
        return x + side * 0.44, y + 0.3, z + 0.48 - side * x * 0.16
    return x + side * z * 0.045, y, z + min(z / 4, 1) * 0.36


def maw_attack(part, point, strike):
    x, y, z = point
    if isinstance(part, tuple) and part[0] == "leg":
        reach = 1 if part[2] < 0 else -1
        spread = max(0, 1 - z / 2.65)
        if strike:
            return x, y - reach * spread * 1.6, z + spread * 1.12
        return x * (1 + spread * 0.15), y, z * 0.65
    if strike:
        # Stretch the dark cavity with the jaws to keep the teeth attached.
        if part == "mouth":
            z = 3.9 + (z - 3.9) * 1.43
        elif isinstance(part, tuple) and part[0] == "horn":
            z += 0.62
        elif part == "fangs":
            z += 0.58
        elif part == "jaw":
            z -= 0.68
        return x, y - 1.05, z * 0.92 + 0.52
    return x * 1.12, y + min(z / 3, 1) * 1.36, z * 0.65


def wingbeat(part, point, side):
    x, y, z = point
    if isinstance(part, tuple) and part[0] == "wing":
        # Rotate about the wing root, with the wrist trailing behind.
        angle = side * 0.71
        reach = abs(x) - 2.6
        height = z - 7.3
        x = part[1] * (2.6 + reach * cos(angle) - height * sin(angle))
        z = 7.3 + height * cos(angle) + reach * sin(angle)
        y += reach * side * 0.2
    return x, y, z - side * 0.54


def animate(obj, model, species):
    # The game samples these same poses by distance and combat phase.
    obj.shape_key_add(name="Basis")
    starts = {index: name for name, index in model.parts.items()}

    def pose(name, deform):
        key = obj.shape_key_add(name=name, from_mix=False)
        for i, vertex in enumerate(key.data):
            if i in starts:
                part = starts[i]
            vertex.co = deform(part, vertex.co)
        return key

    def cycle(key, frames):
        for frame, value in frames:
            key.value = value
            key.keyframe_insert(data_path="value", frame=frame)
        key.value = 0

    if species == "demon_slime":
        for name, height, width, keys in [
            ("Compress", 0.68, 1.18, [(1, 0), (12, 1), (16, 0), (21, 0), (22, 1), (40, 0), (96, 0)]),
            ("Leap", 1.26, 0.82, [(1, 0), (12, 0), (17, 1), (22, 0), (96, 0)]),
            ("Inhale", 1.16, 1.14, [(1, 0), (44, 0), (60, 1), (63, 0), (96, 0)]),
        ]:
            cycle(pose(name, lambda part, p: slime_pose(part, p, height, width)), keys)
        return
    if species == "belfry_gargoyle":
        cycle(pose("Raise", lambda part, p: cast(part, p, False)),
              [(1, 0), (39, 0), (58, 1), (61, 0), (96, 0)])
        cycle(pose("Strike", lambda part, p: cast(part, p, True)),
              [(1, 0), (58, 0), (61, 1), (71, 0), (96, 0)])
        return

    if species == "flying_eye":
        for sign, name in [(1, "Upstroke"), (-1, "Downstroke")]:
            key = pose(name, lambda part, p: wingbeat(part, p, sign))
            cycle(key, [(f, max(0, sign * sin(tau * (f - 1) / 8))) for f in range(1, 97)])
        focus = pose("Focus", lambda part, p: (p.x * 1.2, p.y + 1.5,
                                               7.6 + (p.z - 6.5) * 0.76))
        cycle(focus, [(1, 0), (53, 0), (63, 1), (65, 0), (96, 0)])
        return

    breath = pose("Inhale", lambda part, p: (p.x * 1.035, p.y, p.z * 1.065))
    cycle(breath, [(1, 0), (12, 1), (24, 0), (80, 0), (88, 1), (96, 0)])
    for sign, name in [(1, "Left"), (-1, "Right")]:
        key = pose(name, lambda part, p: ground_step(part, p, sign))
        cycle(key, [(1, 0)] + [(f, max(0, sign * sin(tau * (f - 24) / 12)))
                               for f in range(24, 49, 3)] + [(96, 0)])
    if species == "maw_crawler":
        crouch = pose("Windup", lambda part, p: maw_attack(part, p, False))
        bite = pose("Bite", lambda part, p: maw_attack(part, p, True))
        cycle(crouch, [(1, 0), (49, 0), (62, 1), (64, 0), (96, 0)])
        cycle(bite, [(1, 0), (62, 0), (64, 1), (68, 1), (81, 0), (96, 0)])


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
    bpy.context.scene.frame_end = 96
    materials = {name: material(name, hex_color) for name, hex_color in SWATCHES.items()}
    for index, (name, filename, model) in enumerate([
        ("Maw Crawler", "maw_crawler", maw()),
        ("Flying Eye", "flying_eye", eye()),
        ("Sporeling", "sporeling", mushroom()),
        ("Belfry Gargoyle", "belfry_gargoyle", gargoyle()),
        ("Demon Slime", "demon_slime", demon_slime()),
    ]):
        bpy.ops.object.select_all(action="DESELECT")
        obj = model.create(name, materials)
        animate(obj, model, filename)
        bpy.context.view_layer.objects.active = obj
        obj.select_set(True)
        bpy.ops.export_scene.gltf(
            filepath=str(OUTPUT / f"{filename}.glb"),
            export_format="GLB",
            use_selection=True,
            export_yup=True,
            export_texcoords=False,
            export_morph=True,
            # Bevy needs dense deltas, including zeroes on unmoving material slots.
            export_try_sparse_sk=False,
            export_try_omit_sparse_sk=False,
            export_animation_mode="SCENE",
        )
        obj.location.x = [-36, -21, -6, 9, 31][index]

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
                view.view_location = (0, 0, 9)
                view.view_distance = 81
    bpy.ops.wm.save_as_mainfile(filepath=str(OUTPUT / "enemy_kit.blend"))


if __name__ == "__main__":
    main()

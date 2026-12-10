"""Build the player model, idle and walk clips, and game export.

blender --background --python assets/models/player/build_rogue.py
"""

from math import cos, radians, sin
from pathlib import Path

import bpy
from mathutils import Vector

OUTPUT = Path(__file__).resolve().parent
COLORS = {
    "Charcoal": 0x383E50,
    "Cobalt": 0x3F5CB3,
    "Ice": 0x9CB6F4,
    "Skin": 0xB7765E,
    "Ivory": 0xD5D3BF,
    "Crimson": 0xEA3B42,
    "CrimsonEdge": 0xFF7770,
}


def ring(height, x, y, width, depth, cut=0.56):
    bevel = min(width, depth) * cut
    return [
        (x + dx, y + dy, height)
        for dx, dy in (
            (width - bevel, -depth), (width, -depth + bevel),
            (width, depth - bevel), (width - bevel, depth),
            (-width + bevel, depth), (-width, depth - bevel),
            (-width, -depth + bevel), (-width + bevel, -depth),
        )
    ]


def raise_vertices(vertices, offsets):
    return [(x, y, z + dz) for (x, y, z), dz in zip(vertices, offsets, strict=True)]


def shape_hair(section, swept_corner, temple):
    section[5] = swept_corner
    section[6] = temple
    return section


class Mesh:
    def __init__(self):
        self.vertices = []
        self.faces = []
        self.materials = []
        self.smooth = []

    def face(self, indices, material, smooth=False):
        self.faces.append(tuple(indices))
        self.materials.append(material)
        self.smooth.append(smooth)

    def loft(self, rings, material, panels=None, *, smooth=True):
        first = len(self.vertices)
        sides = len(rings[0])
        for section in rings:
            self.vertices.extend(section)
        self.face(reversed(range(first, first + sides)), material)
        for band in range(len(rings) - 1):
            lower = first + band * sides
            for side in range(sides):
                left = lower + side
                right = lower + (side + 1) % sides
                color = panels.get((band, side), material) if panels else material
                self.face((left, right, right + sides, left + sides), color, smooth)
        last = len(self.vertices) - sides
        self.face(range(last, last + sides), material)

    def plate(self, vertices, material):
        first = len(self.vertices)
        self.vertices.extend(vertices)
        self.face(range(first, len(self.vertices)), material)

    def create(self, name, materials, parent, pivot=(0, 0, 0)):
        origin = Vector(pivot)
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata([Vector(v) - origin for v in self.vertices], [], self.faces)
        mesh.update()
        for material in materials.values():
            mesh.materials.append(material)
        for face, color, smooth in zip(mesh.polygons, self.materials, self.smooth, strict=True):
            face.material_index = mesh.materials.find(color)
            face.use_smooth = smooth
        obj = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(obj)
        obj.parent = parent
        obj.location = origin
        return obj


def jacket_ring(z, y, width, depth, opening, trim):
    outline = ring(z, 0, y, width, depth, cut=0.38)
    front = y - depth
    return outline + [
        (-opening - trim, front - 0.06, z), (-opening, front - 0.19, z),
        (opening, front - 0.19, z), (opening + trim, front - 0.06, z),
    ]


def jacket():
    model = Mesh()
    # Full chest and rounded back taper to the original cropped blue jacket hem.
    rings = [
        jacket_ring(4.39, 0.18, 2.12, 1.68, 0.64, 0.40),
        jacket_ring(5.78, 0.23, 2.39, 1.94, 0.71, 0.46),
        jacket_ring(7.68, -0.07, 2.84, 2.37, 0.84, 0.48),
        jacket_ring(8.79, -0.15, 2.59, 2.15, 0.87, 0.47),
        jacket_ring(9.67, -0.18, 1.66, 1.51, 0.45, 0.39),
    ]
    rings[-1] = raise_vertices(
        rings[-1], (-0.12, 0.18, 0.47, 0.51, 0.51, 0.47, 0.18, -0.12, -0.20, -0.40, -0.40, -0.20)
    )
    panels = {(band, face): "Ice" for band in range(4) for face in (8, 10)}
    panels.update({(band, 9): "Charcoal" for band in range(4)})
    model.loft(rings, "Cobalt", panels)
    return model


def face_ring(z, x, y, width, depth, nose=0.0):
    outline = ring(z, x, y, width, depth, cut=0.60)
    front = y - depth
    return outline + [(x - 0.47, front, z), (x, front - nose, z), (x + 0.47, front, z)]


def head():
    model = Mesh()
    # Keep the swept fringe, but give the skull a rounded rear, a projected brow
    # and nose, and a chin that comes forward from the neck in profile.
    forehead = raise_vertices(
        face_ring(13.45, 0, -0.04, 2.76, 2.83),
        (0.32, 0.15, 0.05, 0.10, 0.12, -0.20, -0.53, -0.45, -0.34, 0.12, 0.35),
    )
    sweep = shape_hair(
        raise_vertices(
            face_ring(14.86, -0.12, 0.09, 3.01, 3.12),
            (-0.21, -0.12, 0.15, 0.18, -0.10, 0.35, 0.25, 0.06, 0.12, -0.12, -0.19),
        ),
        (-3.50, 1.49, 15.07),
        (-3.34, -1.92, 15.19),
    )
    crown = shape_hair(
        raise_vertices(
            face_ring(15.84, -0.37, 0.14, 2.30, 2.45),
            (-0.29, -0.36, 0.06, 0.39, 0.24, 0.81, 0.47, 0.35, 0.26, -0.17, -0.11),
        ),
        (-2.96, 1.30, 16.91),
        (-2.57, -1.32, 16.08),
    )
    panels = {(band, face): "Skin" for band in range(3) for face in (0, 1, 5, 6, 7, 8, 9, 10)}
    model.loft([
        face_ring(9.49, 0, -0.32, 1.26, 1.43),
        face_ring(10.27, 0, -0.57, 2.02, 1.97),
        face_ring(11.62, 0, -0.37, 2.74, 2.50, nose=0.66),
        forehead,
        sweep,
        crown,
    ], "Charcoal", panels)
    for side in (-1, 1):
        # The ears make the face-to-hair transition readable at a ninety-degree turn.
        model.loft([
            ring(10.56, side * 2.27, -0.40, 0.23, 0.24),
            ring(11.06, side * 2.55, -0.36, 0.39, 0.49),
            ring(11.77, side * 2.62, -0.29, 0.41, 0.51),
            ring(12.27, side * 2.63, -0.25, 0.25, 0.30),
        ], "Skin")

    for x, rise in ((-1.11, 0), (1.11, 0.12)):
        y = -2.886
        model.plate([
            (x - 0.56, y, 11.92 + rise), (x + 0.51, y, 11.96 + rise),
            (x + 0.58, y, 12.56 + rise), (x - 0.60, y, 12.65 + rise),
        ], "Charcoal")
        model.plate([
            (x - 0.34, y - 0.01, 11.98 + rise), (x + 0.28, y - 0.01, 12.01 + rise),
            (x + 0.29, y - 0.01, 12.46 + rise), (x - 0.34, y - 0.01, 12.46 + rise),
        ], "Ice")
    return model


def booted_leg(side):
    model = Mesh()
    x = side * 1.25
    toe = -0.97 if side < 0 else 0.80
    panels = {(band, face): "Cobalt" for band in (2, 3) for face in (0, 6, 7)}
    panels[(0, 7)] = "Ice"
    model.loft([
        ring(0.03, x, toe - 0.38, 1.01, 1.54),
        ring(0.63, x, toe - 0.43, 1.13, 1.65),
        ring(1.59, x, toe - 0.11, 1.09, 1.32),
        ring(3.21, x, toe * 0.41 - 0.16, 0.97, 1.11),
        ring(4.95, side * 1.06, 0.12, 1.10, 1.22),
    ], "Charcoal", panels)
    return model


def dagger(model, palm, tip, side):
    axis = (tip - palm).normalized()
    across = axis.cross(Vector((0, -1, 0))).normalized() * side
    normal = axis.cross(across)

    def section(center, outline):
        return [center + across * u + normal * v for u, v in outline]

    base = palm + axis * 0.94
    grip = [(-0.25, -0.26), (0.25, -0.26), (0.25, 0.26), (-0.25, 0.26)]
    model.loft([section(palm - axis * 1.01, grip), section(base, grip)], "Charcoal", smooth=False)

    # A thin swept blade pairs with a shorter blade that has a broad hooked point.
    profile = (
        [(0.01, -0.84, 0.64, 0.0), (0.34, -0.72, 0.87, 0.02),
         (0.67, -0.42, 0.58, 0.46), (0.91, -0.08, 0.18, 0.71)]
        if side < 0 else
        [(0.02, -0.70, 0.77, 0.0), (0.31, -1.02, 1.49, -0.10),
         (0.63, -0.67, 1.14, 0.21), (0.87, -0.25, 0.52, 0.48)]
    )
    first = len(model.vertices)
    sides = 6
    colors = ("CrimsonEdge", "Crimson", "Charcoal", "Charcoal", "Crimson", "CrimsonEdge")
    for travel, back, edge, bend in profile:
        center = base.lerp(tip, travel) + across * bend
        root = edge - min(0.52, (edge - back) * 0.42)
        model.vertices.extend(section(center, [
            (edge, 0), (root, 0.19), (back + 0.17, 0.30),
            (back, 0), (back + 0.17, -0.30), (root, -0.19),
        ]))
    model.face(reversed(range(first, first + sides)), "Charcoal")
    for lower in range(first, len(model.vertices) - sides, sides):
        for i, material in enumerate(colors):
            left = lower + i
            right = lower + (i + 1) % sides
            model.face((left, right, right + sides, left + sides), material)
    point = len(model.vertices)
    model.vertices.append(tip + across * profile[-1][3])
    for i, material in enumerate(colors):
        model.face((point - sides + i, point - sides + (i + 1) % sides, point), material)

    # The broad dagger has an ivory guard, and the long blade has a dark hooked guard.
    quillon = 1.20 if side < 0 else 1.55
    guard = [
        base - across * 0.80 + axis * 0.23,
        base + across * 0.66 + axis * 0.32,
        base + across * quillon + axis * 0.33,
        base + across * 0.30 - axis * 0.39,
        base - across * quillon - axis * 0.53,
    ]
    model.loft([[p - normal * 0.23 for p in guard], [p + normal * 0.23 for p in guard]],
               "Charcoal" if side < 0 else "Ivory", smooth=False)


def sleeve_and_dagger(side):
    model = Mesh()
    wrist = -1.96 if side < 0 else 0.72
    palm = Vector((side * 3.70, wrist, 6.40 if side < 0 else 6.99))
    model.loft([
        ring(palm.z - 0.52, palm.x, wrist, 0.65, 0.61),
        ring(palm.z + 0.39, palm.x, wrist, 0.77, 0.74),
        ring(palm.z + 0.86, palm.x - side * 0.12, wrist * 0.82, 0.76, 0.74),
        ring(7.98, side * 3.48, wrist * 0.57 + 0.22, 0.97, 1.00),
        ring(9.12, side * 2.77, 0.13, 1.05, 1.10),
    ], "Cobalt", {
        **{(0, face): "Skin" for face in range(8)},
        **{(1, face): "Ice" for face in range(8)},
    })
    tip = Vector((-7.66, -5.59, 5.34) if side < 0 else (7.72, 4.93, 8.07))
    dagger(model, palm, tip, side)
    return model


def material_palette():
    def linear(channel):
        srgb = channel / 255
        return srgb / 12.92 if srgb < 0.04045 else ((srgb + 0.055) / 1.055) ** 2.4

    materials = {}
    for name, value in COLORS.items():
        color = tuple(linear((value >> shift) & 255) for shift in (16, 8, 0)) + (1.0,)
        material = bpy.data.materials.new(name)
        material.diffuse_color = color
        surface = material.node_tree.nodes.get("Principled BSDF")
        surface.inputs["Base Color"].default_value = color
        surface.inputs["Roughness"].default_value = 0.9
        materials[name] = material
    return materials


def animate(obj, name, samples, lifts=None):
    """Matching NLA track names combine into a single clip across the player parts."""
    obj.animation_data_create()
    action = bpy.data.actions.new(f"{name} · {obj.name}")
    obj.animation_data.action = action
    height = obj.location.z
    for frame, pitch in samples:
        angle = radians(pitch)
        obj.rotation_euler.x = angle
        obj.keyframe_insert(data_path="rotation_euler", frame=frame, group=name)
        if lifts is not None:
            bottom = min(v.co.z * cos(angle) + v.co.y * sin(angle) for v in obj.data.vertices)
            obj.location.z = lifts.get(frame, 0) - bottom
            obj.keyframe_insert(data_path="location", frame=frame, group=name)
    obj.animation_data.action = None
    obj.rotation_euler.x = 0
    obj.location.z = height
    track = obj.animation_data.nla_tracks.new()
    track.name = name
    track.strips.new(name, 1, action)


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.filepaths.save_version = 0
    scene = bpy.context.scene
    scene.render.fps = 24
    scene.frame_end = 49
    materials = material_palette()

    root = bpy.data.objects.new("Rogue", None)
    root.empty_display_size = 0.5
    bpy.context.collection.objects.link(root)
    body = jacket().create("Cropped Jacket", materials, root)
    head().create("Head", materials, body, (0, -0.19, 9.72))
    animate(body, "Idle", [(1, 1), (25, 2.4), (49, 1)])
    animate(body, "Walk", [(1, 3), (5, 5), (9, 3), (13, 5), (17, 3)])

    for side, label in ((-1, "Left"), (1, "Right")):
        arm = sleeve_and_dagger(side).create(
            f"{label} sleeve and blade", materials, body, (side * 2.72, 0.13, 8.82)
        )
        leg = booted_leg(side).create(f"{label} leg", materials, root, (side * 1.20, 0, 4.73))
        animate(arm, "Idle", [(1, 0), (25, side * 2), (49, 0)])
        animate(arm, "Walk", [(1, side * 15), (9, -side * 15), (17, side * 15)])
        animate(leg, "Idle", [(1, 0), (25, side * 0.6), (49, 0)], {})
        animate(
            leg, "Walk", [(1, -side * 22), (5, 0), (9, side * 22),
                          (13, 0), (17, -side * 22)],
            {5 if side > 0 else 13: 0.95},
        )

    animated = [obj for obj in scene.objects if obj.animation_data]
    for obj in animated:
        obj.animation_data.nla_tracks["Walk"].mute = True
    scene.frame_set(1)
    for screen in bpy.data.screens:
        for area in screen.areas:
            if area.type == "VIEW_3D":
                space = area.spaces.active
                space.shading.color_type = "MATERIAL"
                space.shading.show_specular_highlight = False
                space.overlay.show_overlays = False
                view = space.region_3d
                view.view_perspective = "ORTHO"
                view.view_rotation = Vector((0.55, -1, 0.82)).to_track_quat("Z", "Y")
                view.view_location = (0, 0, 8.25)
                view.view_distance = 26
    bpy.ops.wm.save_as_mainfile(filepath=str(OUTPUT / "dual_dagger_rogue.blend"))

    for obj in animated:
        obj.animation_data.nla_tracks["Walk"].mute = False
    bpy.ops.export_scene.gltf(
        filepath=str(OUTPUT / "dual_dagger_rogue.glb"),
        export_format="GLB",
        export_animation_mode="NLA_TRACKS",
        export_yup=True,
        export_texcoords=False,
    )


if __name__ == "__main__":
    main()

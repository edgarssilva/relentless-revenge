"""Generate the editable Wayfarer and its animated glTF.

blender --background --python assets/models/player/build_wayfarer.py
"""

from math import cos, radians, sin, tau
from pathlib import Path

import bpy
from mathutils import Vector

OUTPUT = Path(__file__).resolve().parent
SWATCHES = {
    "Ochre": 0xBF9055,
    "Leather": 0x72482F,
    "Hair": 0x513228,
    "Plum": 0x523772,
    "Skin": 0xB7765E,
    "Ivory": 0xD5D3BF,
    "Crimson": 0xEA3B42,
    "CrimsonEdge": 0xFF7770,
}


class Sculpture:
    def __init__(self):
        self.vertices = []
        self.faces = []

    def facet(self, indices, color, smooth=False):
        self.faces.append((tuple(indices), color, smooth))

    def band(self, sections, color, panels=None, *, smooth=True):
        """Close a stack of ordered cross-sections, with optional side-panel colors."""
        base = len(self.vertices)
        sides = len(sections[0])
        for ring in sections:
            self.vertices.extend(ring)
        self.facet(reversed(range(base, base + sides)), color)
        for level in range(len(sections) - 1):
            start = base + level * sides
            for side in range(sides):
                left = start + side
                right = start + (side + 1) % sides
                material = panels.get((level, side), color) if panels else color
                self.facet((left, right, right + sides, left + sides), material, smooth)
        top = len(self.vertices)
        self.facet(range(top - sides, top), color)

    def decal(self, vertices, color):
        base = len(self.vertices)
        self.vertices.extend(vertices)
        self.facet(range(base, len(self.vertices)), color)

    def attach(self, name, materials, parent, origin=(0, 0, 0), parent_origin=(0, 0, 0)):
        world_pivot = Vector(origin)
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(
            [Vector(point) - world_pivot for point in self.vertices],
            [],
            [face for face, _, _ in self.faces],
        )
        for material in materials.values():
            mesh.materials.append(material)
        for polygon, (_, material, smooth) in zip(mesh.polygons, self.faces, strict=True):
            polygon.material_index = mesh.materials.find(material)
            polygon.use_smooth = smooth
        mesh.update()
        obj = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(obj)
        obj.parent = parent
        obj.location = world_pivot - Vector(parent_origin)
        return obj


def oval(z, x, y, width, depth, sides=10, *, rise=None):
    """Round cross-section with a small broad face toward the camera."""
    return [
        (x + width * cos(tau * (i + 0.5) / sides),
         y + depth * sin(tau * (i + 0.5) / sides),
         z + (rise[i] if rise else 0))
        for i in range(sides)
    ]


def columns(specs, sides=10):
    return [oval(*entry, sides=sides) for entry in specs]


def tunic():
    shape = Sculpture()
    hem = oval(4.0, 0, 0.08, 2.77, 1.91,
               rise=(0.12, -0.02, -0.41, -0.31, 0.2, 0.18, 0.5, 0.85, 0.47, 0.28))
    shape.band([hem, *columns([
        (4.72, 0, 0.02, 2.78, 1.80),
        (6.36, 0, 0.07, 2.42, 1.63),
        (7.19, 0, 0.03, 2.44, 1.64),
        (8.81, 0, -0.08, 2.58, 1.55),
        (9.80, 0, -0.21, 1.83, 1.25),
        (10.54, 0, -0.14, 1.27, 1.16),
    ])], "Ochre", {
        **{(0, face): "Leather" for face in range(10)},
        **{(2, face): "Leather" for face in range(10)},
    })
    # The collar reads as a single swath of cloth. Its taller back shows above the shoulders.
    shape.band([
        oval(9.27, 0, -0.22, 1.81, 1.43,
             rise=(0.10, 0.40, 0.62, 0.35, 0.25, 0.05, -0.15, -0.38, -0.22, -0.07)),
        oval(10.03, 0, -0.29, 1.86, 1.43,
             rise=(0.28, 0.30, 0.72, 0.40, 0.28, 0.10, 0.05, -0.18, -0.12, 0.09)),
        oval(10.73, 0, -0.14, 1.38, 1.12,
             rise=(0.10, 0.28, 0.25, 0.25, 0.16, 0.07, -0.02, -0.16, -0.09, 0.04)),
    ], "Plum")
    return shape


def head():
    shape = Sculpture()
    # Broad cheeks taper to a shallow chin. The forward flat spans the eye area.
    face = [
        (10.48, 0, -0.77, 1.03, 0.94),
        (11.00, 0, -0.82, 2.05, 1.47),
        (12.20, 0, -0.66, 2.92, 1.96),
        (13.48, 0, -0.55, 2.94, 2.07),
        (14.80, 0, -0.47, 2.75, 1.98),
        (15.83, -0.15, -0.35, 1.87, 1.44),
    ]
    rings = columns(face)
    for section in rings[2:4]:
        # In a ten-sided oval, points 6 and 8 flank the center of the face.
        for point in (6, 8):
            x, _, z = section[point]
            section[point] = (x, -2.54, z)
        x, _, z = section[7]
        section[7] = (x, -2.54, z)
    shape.band(rings, "Skin")
    for x, lift in ((-1.05, 0.02), (1.05, 0.13)):
        # Eye whites, pupil and brow sit flush with the face plane.
        shape.decal([
            (x - 0.49, -2.557, 12.30 + lift), (x + 0.43, -2.557, 12.29 + lift),
            (x + 0.42, -2.557, 12.82 + lift), (x - 0.52, -2.557, 12.88 + lift),
        ], "Ivory")
        shape.decal([
            (x - 0.19, -2.571, 12.32 + lift), (x + 0.23, -2.571, 12.32 + lift),
            (x + 0.26, -2.571, 12.82 + lift), (x - 0.20, -2.571, 12.82 + lift),
        ], "Hair")
        shape.decal([
            (x - 0.55, -2.565, 12.90 + lift), (x + 0.47, -2.565, 12.87 + lift),
            (x + 0.53, -2.565, 13.13 + lift), (x - 0.55, -2.565, 13.23 + lift),
        ], "Hair")
    shape.decal([
        (-0.37, -2.39, 11.32), (0.32, -2.39, 11.35),
        (0.28, -2.42, 11.52), (-0.33, -2.42, 11.49),
    ], "Leather")

    # A swept, asymmetrical hairline frames the eyes and leaves the jaw visible in profile.
    hairline = oval(13.13, -0.03, -0.22, 3.02, 2.42, rise=(
        -0.64, -1.65, -1.86, -1.78, -1.13, -0.40, 0.26, 0.55, 0.69, -0.96,
    ))
    crown = oval(16.34, -0.38, -0.23, 1.92, 1.58, rise=(
        0.04, 0.14, 0.32, 0.20, 0.43, 0.57, 0.09, 0.33, 0.06, -0.20,
    ))
    shape.band([
        hairline,
        oval(15.25, -0.16, -0.27, 3.19, 2.56,
             rise=(-0.04, -0.12, 0.07, 0.16, 0.40, 0.48, 0.20, 0.17, 0.34, 0.15)),
        crown,
    ], "Hair")

    # A long side fringe provides a point at the temple when seen from either game side.
    shape.band(columns([
        (11.95, -2.30, -2.01, 0.09, 0.12),
        (13.10, -2.47, -2.04, 0.55, 0.28),
        (14.52, -1.92, -2.12, 0.79, 0.51),
        (15.43, -1.06, -1.36, 0.79, 0.74),
    ], 8), "Hair")
    return shape


def ponytail():
    shape = Sculpture()
    # Tied high and curled down off-center, so the profile and rear each read differently.
    shape.band(columns([
        (10.28, 2.65, 2.13, 0.12, 0.14),
        (11.20, 2.70, 2.77, 0.66, 0.82),
        (12.58, 2.42, 3.06, 1.18, 1.13),
        (14.25, 1.23, 2.82, 1.16, 1.07),
        (15.02, 0.33, 2.16, 0.58, 0.59),
    ], 8), "Hair")
    shape.band(columns([
        (14.37, 0.61, 2.17, 0.61, 0.61),
        (14.94, 0.39, 2.10, 0.64, 0.62),
    ], 8), "Plum")
    return shape


def boot(side):
    shape = Sculpture()
    x = side * 1.32
    toe = -0.68 if side < 0 else 0.48
    shape.band(columns([
        (0.02, x, toe - 0.41, 1.11, 1.48),
        (0.49, x, toe - 0.52, 1.21, 1.55),
        (1.20, x, toe - 0.15, 1.19, 1.26),
        (2.31, x, toe + 0.14, 0.99, 1.02),
        (3.17, x, toe * 0.5, 1.06, 1.01),
        (4.93, side * 1.14, 0.16, 1.09, 0.99),
    ], 8), "Leather", {
        **{(0, face): "Hair" for face in range(8)},
        **{(4, face): "Plum" for face in range(8)},
    })
    return shape


def knife(shape, palm, tip, wide):
    axis = (tip - palm).normalized()
    across = axis.cross(Vector((0, -1, 0))).normalized()
    if wide:
        across = -across
    normal = axis.cross(across)

    def section(center, points):
        return [center + across * x + normal * y for x, y in points]

    base = palm + axis * 0.81
    grip = [(-0.25, -0.22), (0.25, -0.22), (0.25, 0.22), (-0.25, 0.22)]
    shape.band([section(palm - axis * 0.84, grip), section(base, grip)], "Hair", smooth=False)
    guard = [(-0.83, 0), (-0.34, -0.32), (0.58, -0.17),
             (0.96, 0), (0.57, 0.28), (-0.38, 0.31)]
    shape.band([section(base - axis * 0.2, guard), section(base + axis * 0.15, guard)],
               "Ivory" if wide else "Hair", smooth=False)
    profiles = (
        [(0.01, 0.63, 0), (0.38, 1.11, -0.12), (0.71, 0.80, 0.26), (0.91, 0.35, 0.59)]
        if wide else
        [(0.01, 0.48, 0), (0.36, 0.72, 0.16), (0.67, 0.55, 0.42), (0.92, 0.20, 0.68)]
    )
    start = len(shape.vertices)
    ring_size = 6
    colors = ("CrimsonEdge", "Crimson", "Hair", "Hair", "Crimson", "CrimsonEdge")
    for distance, width, bend in profiles:
        center = base.lerp(tip, distance) + across * bend
        cut = width - min(width * 0.56, 0.46)
        shape.vertices.extend(section(center, [
            (width, 0), (cut, 0.20), (-width + 0.20, 0.28), (-width, 0),
            (-width + 0.20, -0.28), (cut, -0.20),
        ]))
    shape.facet(reversed(range(start, start + ring_size)), "Hair")
    point = len(shape.vertices)
    for lower in range(start, point - ring_size, ring_size):
        for i, material in enumerate(colors):
            here = lower + i
            next_point = lower + (i + 1) % ring_size
            shape.facet((here, next_point, next_point + ring_size, here + ring_size), material)
    shape.vertices.append(tip + across * profiles[-1][2])
    for i, material in enumerate(colors):
        shape.facet((point - ring_size + i, point - ring_size + (i + 1) % ring_size, point), material)


def arm(side):
    shape = Sculpture()
    palm = Vector((side * 3.33, -2.03 if side < 0 else 0.77, 5.86 if side < 0 else 6.68))
    shape.band(columns([
        (palm.z - 0.53, palm.x, palm.y, 0.55, 0.55),
        (palm.z + 0.23, palm.x, palm.y, 0.72, 0.69),
        (palm.z + 0.67, palm.x, palm.y * 0.82, 0.80, 0.77),
        (7.92, side * 3.05, palm.y * 0.39, 0.83, 0.88),
        (8.89, side * 2.51, -0.01, 1.04, 1.03),
        (9.64, side * 2.23, -0.09, 0.58, 0.77),
    ], 8), "Ochre", {
        **{(0, face): "Skin" for face in range(8)},
        **{(1, face): "Leather" for face in range(8)},
    })
    tip = Vector((-6.18, -5.84, 5.04) if side < 0 else (6.28, 4.12, 7.59))
    knife(shape, palm, tip, wide=side > 0)
    return shape


def make_materials():
    def linear(channel):
        srgb = channel / 255
        return srgb / 12.92 if srgb < 0.04045 else ((srgb + 0.055) / 1.055) ** 2.4

    materials = {}
    for name, value in SWATCHES.items():
        rgba = tuple(linear((value >> shift) & 255) for shift in (16, 8, 0)) + (1.0,)
        material = bpy.data.materials.new(name)
        material.diffuse_color = rgba
        surface = material.node_tree.nodes.get("Principled BSDF")
        surface.inputs["Base Color"].default_value = rgba
        surface.inputs["Roughness"].default_value = 0.91
        materials[name] = material
    return materials


def key_pose(obj, clip, samples, lifts=None):
    obj.animation_data_create()
    action = bpy.data.actions.new(f"{clip} · {obj.name}")
    obj.animation_data.action = action
    rest = obj.location.z
    for frame, pitch in samples:
        angle = radians(pitch)
        obj.rotation_euler.x = angle
        obj.keyframe_insert(data_path="rotation_euler", frame=frame, group=clip)
        if lifts is not None:
            ground = min(v.co.z * cos(angle) + v.co.y * sin(angle) for v in obj.data.vertices)
            obj.location.z = lifts.get(frame, 0) - ground
            obj.keyframe_insert(data_path="location", frame=frame, group=clip)
    obj.rotation_euler.x = 0
    obj.location.z = rest
    obj.animation_data.action = None
    track = obj.animation_data.nla_tracks.new()
    track.name = clip
    track.strips.new(clip, 1, action)


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.filepaths.save_version = 0
    scene = bpy.context.scene
    scene.render.fps = 24
    scene.frame_end = 49
    materials = make_materials()
    root = bpy.data.objects.new("Wayfarer", None)
    root.empty_display_size = 0.5
    bpy.context.collection.objects.link(root)

    body = tunic().attach("Tunic and scarf", materials, root)
    head_origin = (0, -0.49, 10.64)
    face = head().attach("Head and fringe", materials, body, head_origin)
    tail = ponytail().attach("Ponytail", materials, face, (0.46, 1.94, 14.56), head_origin)
    key_pose(body, "Idle", [(1, 1), (25, 2.2), (49, 1)])
    key_pose(body, "Walk", [(1, 4), (5, 6), (9, 4), (13, 6), (17, 4)])
    key_pose(tail, "Idle", [(1, 0), (20, 3), (49, 0)])
    key_pose(tail, "Walk", [(1, 0), (5, -8), (9, 0), (13, -8), (17, 0)])

    for side, label in ((-1, "Left"), (1, "Right")):
        sleeve = arm(side).attach(f"{label} sleeve and dagger", materials, body, (side * 2.48, 0, 9.02))
        leg = boot(side).attach(f"{label} boot", materials, root, (side * 1.19, 0, 4.71))
        key_pose(sleeve, "Idle", [(1, 0), (25, side * 2), (49, 0)])
        key_pose(sleeve, "Walk", [(1, side * 13), (9, -side * 13), (17, side * 13)])
        key_pose(leg, "Idle", [(1, 0), (25, side * 0.55), (49, 0)], {})
        key_pose(leg, "Walk", [(1, -side * 23), (5, 0), (9, side * 23), (13, 0), (17, -side * 23)],
                 {5 if side > 0 else 13: 0.75})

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
                view.view_rotation = Vector((0.58, -1, 0.80)).to_track_quat("Z", "Y")
                view.view_location = (0, 0, 8.0)
                view.view_distance = 25
    bpy.ops.wm.save_as_mainfile(filepath=str(OUTPUT / "wayfarer.blend"))

    for obj in animated:
        obj.animation_data.nla_tracks["Walk"].mute = False
    bpy.ops.export_scene.gltf(
        filepath=str(OUTPUT / "wayfarer.glb"),
        export_format="GLB",
        export_animation_mode="NLA_TRACKS",
        export_yup=True,
        export_texcoords=False,
    )


if __name__ == "__main__":
    main()

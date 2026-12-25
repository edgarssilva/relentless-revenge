"""hero.blend to hero.glb, the model the game loads.

blender -b assets/models/player/hero.blend --python-exit-code 1 -P assets/models/player/build_hero.py

Open hero.blend to change him. Every clip is an action with held poses, at 60 frames
a second. The blades hang on their own bones, blade.R and blade.L, and come from
blades.blend. Nothing here is saved back to the Blender file.
"""

import json
import struct
from pathlib import Path

import bpy
from mathutils import Matrix

OUT = Path(__file__).with_name("hero.glb")
SCALE = 12.5  # game units in a metre

# One column each in the picture the game paints him with. The same order as
# hero_columns and dagger_columns in src/rendering/repaint.rs, the colors are in
# assets/colors.yaml.
HERO = {
    "Skin": "skin",
    "Eyes": "shaded_skin",
    "Hair": "hair",
    "Hair light": "hair",
    "Hair dark": "hair",
    "Hood": "hood",
    "Hood inside": "hood_inside",
    "Shirt": "shirt",
    "Trousers": "trousers",
    "Trousers shade": "trousers_shade",
    "Boots": "boots",
    "Revenge hood": "revenge_hood",
    "Revenge hood inside": "revenge_hood_inside",
    "Revenge hair": "revenge_hair",
}
HERO_COLUMNS = [
    "skin", "shaded_skin", "hair", "hood", "hood_inside",
    "shirt", "trousers", "trousers_shade", "boots",
    "revenge_hood", "revenge_hood_inside", "revenge_hair",
]
BLADE_COLUMNS = ["body", "light", "deep", "shell", "crack", "grip"]
CLIPS = ["Idle", "Walk", "Slash", "Return", "Cross", "Flip", "Dash", "Channel"]
NODES = ["Red blade", "Blue blade", "Eye"]
# Drawings of his hood and hair. src/player/hood.rs shows one of each at a time.
DRAWINGS = [
    "Hood", "Hood 1", "Hood 2", "Hood 3", "Hood 4", "Hood 5", "Hood 6",
    "Hair", "Hair blown", "Hair free 1", "Hair free 2", "Hair free 3",
]


def paint(mesh, columns, count, along):
    """Point every face at its column. `along` gives the second coordinate."""
    uvs = [layer for layer in mesh.uv_layers]
    for layer in uvs:
        mesh.uv_layers.remove(layer)
    layer = mesh.uv_layers.new(name="Paint")
    for face in mesh.polygons:
        x = (columns[face.material_index] + 0.5) / count
        for loop in face.loop_indices:
            layer.data[loop].uv = (x, along(mesh.vertices[mesh.loops[loop].vertex_index].co))


def one_material(mesh, material):
    mesh.materials.clear()
    mesh.materials.append(material)
    for face in mesh.polygons:
        face.material_index = 0


def build():
    scene = bpy.context.scene
    rig = bpy.data.objects["Player skeleton"]
    hero = bpy.data.materials.new("Hero")
    for part in [part for part in scene.objects if part.type == "MESH"]:
        mesh = part.data
        part.hide_viewport = part.hide_render = False
        for modifier in [m for m in part.modifiers if m.type == "SUBSURF"]:
            part.modifiers.remove(modifier)
        names = [material.name for material in mesh.materials]
        if part.name in NODES:
            # The game reads how far up the blade a point is, zero at the grip.
            heights = [vertex.co.z for vertex in mesh.vertices]
            low, high = min(heights), max(heights)
            columns = [BLADE_COLUMNS.index(name.split()[1]) for name in names]
            paint(mesh, columns, len(BLADE_COLUMNS), lambda p: 1 - (p.z - low) / (high - low))
            one_material(mesh, bpy.data.materials.new(part.name))
            # Its own axes are in game units, so daggers.rs can measure along it.
            mesh.transform(Matrix.Scale(SCALE, 4))
            part.matrix_basis = part.matrix_basis @ Matrix.Scale(1 / SCALE, 4)
        else:
            columns = [HERO_COLUMNS.index(HERO[name]) for name in names]
            paint(mesh, columns, len(HERO_COLUMNS), lambda _: 0.5)
            one_material(mesh, hero)
    rig.scale = (SCALE,) * 3
    for extra in [extra for extra in scene.objects if extra.type in {"LIGHT", "CAMERA"}]:
        bpy.data.objects.remove(extra)
    bpy.ops.export_scene.gltf(
        filepath=str(OUT), export_format="GLB", export_yup=True, export_animations=True,
        export_animation_mode="ACTIONS", export_force_sampling=False,
        export_optimize_animation_size=False,
    )


def check():
    data = OUT.read_bytes()
    length = struct.unpack_from("<I", data, 12)[0]
    gltf = json.loads(data[20 : 20 + length])
    clips = {clip["name"]: clip for clip in gltf["animations"]}
    assert sorted(clips) == sorted(CLIPS), sorted(clips)
    for name, clip in clips.items():
        ways = {sampler.get("interpolation", "LINEAR") for sampler in clip["samplers"]}
        assert ways == {"STEP"}, f"{name} moves between its poses: {ways}"
    nodes = {node.get("name") for node in gltf["nodes"]}
    missing = set(NODES + DRAWINGS) - nodes
    assert not missing, f"missing {missing}"
    materials = {material["name"] for material in gltf["materials"]}
    assert materials == {"Hero", "Red blade", "Blue blade"}, materials
    for mesh in gltf["meshes"]:
        for part in mesh["primitives"]:
            assert "TEXCOORD_0" in part["attributes"], mesh["name"]
    joints = len(gltf["skins"][0]["joints"])
    print(f"{OUT.name}: {len(data) // 1024} KB, {joints} bones, {len(clips)} clips. All good.")


build()
check()

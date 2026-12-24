"""Check the shipped player in Blender, independently of the source scene.

blender -b --factory-startup --python-exit-code 1 -P assets/models/player/check_scarf.py
"""
from math import radians
from pathlib import Path

import bpy
import numpy as np
from mathutils import Quaternion, Vector


def points(obj):
    return np.array([(*v.co, 1.) for v in obj.data.vertices])


def blade_sweep(obj, side):
    # Sample both directions of the game's camera adjustment about the
    # palm-to-tip axis in the Blender coordinate system.
    axis = Vector((side * 2.69, 0, -7.7)).normalized()
    vertices = points(obj)
    return np.vstack([
        vertices @ np.asarray(Quaternion(axis, radians(angle)).to_matrix().to_4x4()).T
        for angle in range(-65, 66, 5)
    ])


def lowest(obj, vertices):
    return float((vertices @ np.asarray(obj.matrix_world)[2]).min())


def check():
    scene = bpy.context.scene
    scene.render.fps = 60
    scene.render.fps_base = 1.
    path = Path(__file__).with_name("scarf_rogue.glb")
    bpy.ops.import_scene.gltf(filepath=str(path))
    rig = scene.objects["Rogue"]
    parts = {obj.name: obj for obj in rig.children_recursive}
    assert "Fringe" in parts, "Missing shader eye anchor"
    palette = bpy.data.materials["Rogue palette"]
    assert any(node.type == "TEX_IMAGE" and node.image and node.image.size[1] == 3
               for node in palette.node_tree.nodes), "Expected shadow, base and light rows"
    for obj in parts.values():
        if obj.type == "MESH":
            assert obj.active_material == palette and obj.data.uv_layers.active, obj.name

    blades = []
    for name, hand, side in [("Bloodthorn", "Left fang", -1), ("Ashen", "Right fang", 1)]:
        blade = parts[name]
        assert blade.parent == parts[hand], f"{name} must pivot under {hand}"
        blades.append((blade, blade_sweep(blade, side)))
    shoes = [(parts[name], points(parts[name])) for name in ("Left sneaker", "Right sneaker")]

    # The glTF importer also activates the first clip. Play only the NLA
    # tracks under test. Bevy applies the flip's flight path after posing.
    joints = [obj.animation_data for obj in [rig, *parts.values()] if obj.animation_data]
    for anim in joints:
        anim.action = None
    for clip, frames in dict(Idle=120, Walk=36, Slash=60, Return=60, Cross=60,
                             Flip=60, Dash=60, Channel=48).items():
        for anim in joints:
            for track in anim.nla_tracks:
                track.mute = track.name != clip
        strip = rig.animation_data.nla_tracks[clip].strips[0]
        assert abs(strip.frame_end - strip.frame_start - frames) < .001, clip
        clearance = float("inf")
        for frame in range(frames + 1):
            scene.frame_set(round(strip.frame_start) + frame)
            contact = min(lowest(*shoe) for shoe in shoes)
            assert abs(contact) < .01, f"{clip} frame {frame}: sole at {contact:.3f}"
            for blade, vertices in blades:
                height = lowest(blade, vertices)
                assert height > 0, f"{clip} frame {frame}: {blade.name} below ground"
                clearance = min(clearance, height)
        print(f"{clip} · {frames} frames · minimum sampled blade clearance {clearance:.3f}")


if __name__ == "__main__":
    check()

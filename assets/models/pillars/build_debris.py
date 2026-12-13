"""Rebuild with blender --background --python assets/models/pillars/build_debris.py."""

import sys
from math import cos, radians, sin
from pathlib import Path

import bpy

OUTPUT = Path(__file__).resolve().parent
sys.path.insert(0, str(OUTPUT))
sys.dont_write_bytecode = True
from build_pillars import PillarMesh


def chip(mesh, x, y, size, angle):
    mesh.masonry([(0, size, size * .29), (size * .93, size * .8, size * .31)],
                 offset=(x, y), angle=angle,
                 fracture=tuple(size * v for v in (.04, -.21, -.32, .05, .25, .48, .26, .12)))


def fallen_shaft():
    mesh = PillarMesh()
    mesh.masonry([(0, 1.52, .35), (.48, 1.52, .35), (.85, 1.15, .26),
                  (1.1, 1.24, .26), (1.32, 1.24, .26), (1.5, 1.12, .26),
                  (5.85, 1.03, .31)], fracture=(.15, .55, -.5, -.8, -.2, .7, .3, -.36))
    # Lay the column on its collar with the broken end sunk into the floor.
    mesh.vertices = [(z - 3.1, y, 1.42 - x - z * .085) for x, y, z in mesh.vertices]
    chip(mesh, 2.4, -1.6, .61, 25)
    chip(mesh, 1.2, -1.96, .34, -12)
    return mesh


def capital():
    mesh = PillarMesh()
    mesh.masonry([(0, 1.82, .42), (.32, 2.28, .53), (.79, 2.28, .53),
                  (1.25, 1.55, .4), (1.52, 1.66, .35), (1.73, 1.28, .3),
                  (2.36, 1.2, .35)], fracture=(-.38, -.44, .1, .52, .67, .23, .05, -.13))
    chip(mesh, -2.48, -.82, .56, 23)
    chip(mesh, 1.82, 2.1, .44, -15)
    return mesh


def arch():
    mesh = PillarMesh()
    # Three tapered voussoirs still following the curve of a collapsed arch.
    for x, y, angle, height in [(-2.16, -.25, 21, 1.03), (0, .23, 3, 1.68), (2.11, -.38, -27, 1.3)]:
        first = len(mesh.vertices)
        mesh.masonry([(0, 1, .14), (height - .21, 1, .14), (height, .83, .12)])
        c, s = cos(radians(angle)), sin(radians(angle))
        for i in range(first, len(mesh.vertices)):
            u, v, z = mesh.vertices[i]
            u *= .91 + .19 * v
            mesh.vertices[i] = (x + c*u - s*v, y + s*u + c*v, z)
    chip(mesh, 1, -1.48, .56, 20)
    return mesh


def rubble():
    mesh = PillarMesh()
    for block in [(-1, .28, 1.14, 14), (1.18, -.4, .94, -21), (-.43, -1.26, .52, 28),
                  (2.32, .71, .47, 42), (-2.47, -.68, .39, 5)]:
        chip(mesh, *block)
    return mesh


bpy.ops.wm.read_factory_settings(use_empty=True)
stone = bpy.data.materials.new("Weathered masonry")
for build in (fallen_shaft, capital, arch, rubble):
    bpy.ops.object.select_all(action="DESELECT")
    obj = build().create(build.__name__, stone)
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.export_scene.gltf(filepath=str(OUTPUT / f"{build.__name__}.glb"),
                              export_format="GLB", use_selection=True, export_yup=True,
                              export_texcoords=False, export_normals=True)

"""Rebuild with blender --background --python assets/models/pillars/build_foundations.py.

A bay spans two tiles. Its origin is the center of the upper seam.
"""
from math import cos, pi, sin
from pathlib import Path
import sys
import bpy

OUTPUT = Path(__file__).resolve().parent
sys.path.insert(0, str(OUTPUT))
sys.dont_write_bytecode = True
from build_pillars import PillarMesh


def prism(mesh, profile, depth):
    """Extrude a counterclockwise X/Z outline along Y."""
    base = len(mesh.vertices)
    count = len(profile)
    for y in (-depth, depth):
        mesh.vertices.extend((x, y, z) for x, z in profile)
    mesh.faces.append(tuple(range(base, base + count)))
    mesh.faces.append(tuple(reversed(range(base + count, base + 2 * count))))
    for i in range(count):
        a, b = base + i, base + (i + 1) % count
        mesh.faces.append((a, a + count, b + count, b))


def chain(mesh, x, length):
    for i in range(length):
        base = len(mesh.vertices)
        for radius in (.65, .29):
            for y in (-.18, .18):
                for j in range(10):
                    theta = 2 * pi * j / 10
                    u = radius * cos(theta)
                    z = -1.35 - 1.94 * i + (radius + .76) * sin(theta)
                    mesh.vertices.append((x + u, y, z) if i % 2 else (x + y, u, z))
        for a, b in [(0, 10), (10, 30), (30, 20), (20, 0)]:
            for j in range(10):
                k = (j + 1) % 10
                mesh.faces.append(tuple(base + v for v in (a+j, a+k, b+k, b+j)))


def bay(broken):
    mesh = PillarMesh()
    for side in (-1, 1):
        x = side * 8.6
        if broken and side == 1:
            continue
        mesh.masonry([(-54, 1.32, .3), (-14, 1.25, .3), (-13.4, 1.7, .3),
                      (-12.3, 1.7, .3), (-11.6, 1.4, .3), (0, 1.4, .3)], offset=(x, 0))
    # Segmented stone arch with a projecting keystone.
    def arc(i, radius):
        t = i * pi / 12
        return radius * cos(t), -12 + radius * 1.35 * sin(t)

    for i in range(12):
        if broken and i < 7:
            continue
        prism(mesh, [arc(i, 7.2), arc(i, 8.62), arc(i+1, 8.62), arc(i+1, 7.2)],
              1.42 if i % 2 else 1.55)
        a, b = arc(i, 8.62), arc(i+1, 8.62)
        prism(mesh, [b, a, (a[0], 0), (b[0], 0)], 1.17)
    if broken:
        chain(mesh, 3.4, 9)
        prism(mesh, [(1, -1.6), (4.5, -2.2), (6.1, 0), (1, 0)], 1.15)
    else:
        # Two thin, branching roots caught in the mortar.
        prism(mesh, [(-4.8, -3), (-4.2, -7), (-4.9, -11.2), (-3.82, -7), (-4.43, -3)], .18)
        prism(mesh, [(-4.1, -6.5), (-3, -9), (-3.92, -6.2)], .13)
        prism(mesh, [(-.68, -3.2), (.68, -3.2), (1.24, 0), (-1.24, 0)], 1.68)
    return mesh


def fragments():
    mesh = PillarMesh()
    for x, z, size, angle in [(-6, -6, 1.65, 16), (-3, -11, .75, 35),
                              (3, -18, 2.45, -19), (7, -21, .94, 12)]:
        mesh.masonry([(z, size, size*.32), (z + size*1.35, size*.92, size*.22)],
                     offset=(x, 0), angle=angle,
                     fracture=(.2, -.3, -.22, .12, .48, .16, .08, .11))
    return mesh


bpy.ops.wm.read_factory_settings(use_empty=True)
stone = bpy.data.materials.new("Undercroft")
for name, mesh in (("vault", bay(False)), ("broken_vault", bay(True)), ("suspended", fragments())):
    bpy.ops.object.select_all(action="DESELECT")
    obj = mesh.create(name, stone)
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.export_scene.gltf(filepath=str(OUTPUT / f"{name}.glb"), use_selection=True,
                              export_format="GLB", export_yup=True, export_texcoords=False)

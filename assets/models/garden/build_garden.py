"""Run blender -b -P assets/models/garden/build_garden.py to rebuild both props."""
from math import cos, sin, tau
from pathlib import Path
import bpy
from mathutils import Vector

OUT = Path(__file__).parent
bpy.ops.wm.read_factory_settings(use_empty=True)
vertices, faces, slots = [], [], []


def face(slot, *points):
    start = len(vertices)
    vertices.extend(points)
    faces.append(tuple(range(start, len(vertices))))
    slots.append(slot)


def stem(slot, points, radii):
    rings = []
    for i, (point, radius) in enumerate(zip(points, radii)):
        axis = (Vector(points[min(i+1, len(points)-1)]) - Vector(points[max(0, i-1)])).normalized()
        u = Vector((0, 1, 0)).cross(axis).normalized()
        v = axis.cross(u)
        ring = [Vector(point) + radius*(cos(a*tau/6)*u + sin(a*tau/6)*v) for a in range(6)]
        if rings:
            prev = rings[-1]
            for j in range(6):
                face(slot, prev[j-1], prev[j], ring[j], ring[j-1])
        rings.append(ring)
    face(slot, *rings[-1])


def leaf(slot, base, angle, length, width, rise, curl):
    # Folded leaf with a central rib and a downturned tip.
    forward = Vector((cos(angle), sin(angle), 0))
    side = Vector((-sin(angle), cos(angle), 0))
    up = Vector((0, 0, 1))
    root = Vector(base)
    middle = root + forward*length*0.52 + up*rise
    ridge = middle + up*width*0.48
    tip = root + forward*length + up*(rise+curl)
    for sign in (-1, 1):
        wing = middle + side*width*sign
        for triangle in [(root, ridge, wing), (ridge, tip, wing)]:
            face(slot, *(triangle if sign > 0 else reversed(triangle)))
        face(slot, *( (root, wing, tip) if sign > 0 else (root, tip, wing) ))


def export(name, colors):
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(vertices, [], faces)
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    for label, color in colors:
        mat = bpy.data.materials.new(label)
        mat.diffuse_color = (*color, 1)
        mesh.materials.append(mat)
    for poly, slot in zip(mesh.polygons, slots):
        poly.material_index = slot
    bpy.ops.object.select_all(action='DESELECT')
    obj.select_set(True)
    bpy.ops.export_scene.gltf(filepath=str(OUT / (name+'.glb')), use_selection=True,
                              export_format='GLB', export_yup=True)
    vertices.clear()
    faces.clear()
    slots.clear()


for i in range(11):
    leaf(0, (0, 0, 0.3), i*tau/11, 5.2 + i%3, 1.4, 1.6+i%3*0.4, -1.2)
stem(0, [(0, 0, 0), (0.4, 0, 2), (0, 0, 4)], [0.8, 0.62, 1.2])
for i in range(7):
    leaf(1, (0, 0, 3.4), i*tau/7, 5.4, 1.65, 1.4, -0.5)
    leaf(2, (0, 0, 3.6), (i+0.5)*tau/7, 3.6, 1.25, 1.25, 1.4)
stem(3, [(0, 0, 4), (0, 0, 6), (0, 0, 6.7)], [1.4, 1.65, 0.8])
export('blightbloom', [('Leaves', (.1,.35,.08)), ('Corolla', (.7,.03,.15)),
                       ('Petals', (.95,.32,.06)), ('Pollen', (1,.87,.41))])

# Local +X points over the cliff. Each root follows the lip then drops.
for i, y in enumerate((-2.8, 0, 2.6)):
    drop = (9, 17, 12)[i]
    stem(0, [(-5,y*.4,-.4), (-2,y,.7), (2,y-.6,1.1), (5.6,y,.4),
             (6.2,y+.6,-3), (5.8,y,-drop*.64), (6.6,y-.7,-drop)],
         [.22, .76, .9, .8, .57, .34, .06])
    for j in range(1, drop, 2):
        leaf(1, (6,y,-j), 1 if j%4==1 else -1, 2.3, .92, .4, -1.9)
for i in range(12):
    leaf(1, (1,0,1.1), i*tau/12, 3.6+i%3, 1.1, 1.5+i%4*.55, -.95)
export('trailing_roots', [('Bark', (.25,.1,.06)), ('Fern', (.17,.47,.12))])

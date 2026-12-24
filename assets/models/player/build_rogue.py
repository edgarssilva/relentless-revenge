"""Build the dual-dagger player, action clips, and game export.

blender --background --python assets/models/player/build_rogue.py
Add -- --scarf to build the playable scarf rogue.
Add -- --set-021 to build the alternate rig and standalone weapons.
"""

import runpy
import sys
from math import cos, radians, sin, tau
from pathlib import Path

import bpy
from mathutils import Euler, Vector

OUTPUT = Path(__file__).resolve().parent
alternate = "--set-021" in sys.argv
scarf_rogue = "--scarf" in sys.argv
outfit = None
model = "dual_dagger_rogue"
thigh_length, shin_length, sole_height = 3.09, 2.95, .7
if alternate or scarf_rogue:
    blades = runpy.run_path(str(OUTPUT / "set_021.py"))
if alternate:
    model = "rogue_set_021"
elif scarf_rogue:
    outfit = runpy.run_path(str(OUTPUT / "scarf_rogue.py"))
    model = "scarf_rogue"
    thigh_length, shin_length, sole_height = outfit["THIGH"], outfit["SHIN"], outfit["SOLE"]

COLORS = {
    "Charcoal": 0x383E50,
    "Slate": 0x4A5365,
    "Ice": 0x9CB6F4,
    "Skin": 0xB7765E,
    "Ivory": 0xD5D3BF,
    "Crimson": 0xEA3B42,
    "CrimsonEdge": 0xFF7770,
}


def ring(height, x, y, width, depth):
    return [(x + width*cos(i*tau/12), y + depth*sin(i*tau/12), height)
            for i in range(12)]


class Mesh:
    def __init__(self):
        self.vertices = []
        self.faces = []
        self.materials = []

    def face(self, indices, material):
        self.faces.append(tuple(indices))
        self.materials.append(material)

    def loft(self, rings, material, accent=None):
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
                color = accent if accent and side in (0, sides-1) else material
                self.face((left, right, right + sides, left + sides), color)
        last = len(self.vertices) - sides
        self.face(range(last, last + sides), material)

    def create(self, name, materials, parent):
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(self.vertices, [], self.faces)
        mesh.update()
        for material in materials.values():
            mesh.materials.append(material)
        for face, color in zip(mesh.polygons, self.materials, strict=True):
            face.use_smooth = len(face.vertices) == 4 and color != "CrimsonEdge"
            face.material_index = mesh.materials.find(color)
        obj = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(obj)
        obj.parent = parent
        return obj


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


def part(name, parent, pivot, *pieces, fang=None):
    """Loft elliptical sections in joint space. Rows are z, half width/depth, optional x/y."""
    mesh = Mesh()
    for color, *rows in pieces:
        sections = []
        for z, w, d, *offset in rows:
            x, y = (offset + [0, 0])[:2]
            sections.append(ring(z, x, y, w, d))
        mesh.loft(sections, color)
    if fang is not None:
        if alternate:
            blades["weapon"](mesh, fang, held=True)
        else:
            add_fang(mesh, fang)
    obj = mesh.create(name, palette, parent)
    if alternate and fang is not None:
        blades["finish"](obj)
    obj.location = pivot
    return obj


def build_head(chest):
    pieces = [
        ("Skin", (.05, .39, .54, 0, -.77), (.36, .96, 1, 0, -.49),
         (1.13, 1.44, 1.55), (2.12, 1.49, 1.53), (2.85, 1.16, 1.21)),
        ("Skin", (.78, .14, .14, 0, -1.61), (1.29, .16, .17, 0, -1.44)),
        ("Charcoal", (.54, .31, .06, 0, -1.49), (.63, .34, .05, 0, -1.5)),
        ("Charcoal", (.36, .7, .54, 0, .88), (1.23, 1.51, 1.22, 0, .6),
         (2.16, 1.73, 1.74, 0, .08), (2.91, 1.56, 1.58, 0, .13),
         (3.47, 1.05, 1.1, 0, .28), (3.68, .47, .58, 0, .33)),
    ]
    for s in (-1, 1):
        pieces.extend([
            ("Skin", (.79, .13, .15, 1.31*s), (1.42, .29, .28, 1.41*s),
             (1.68, .12, .13, 1.43*s)),
            ("Ice", (1.04, .35, .19, .58*s, -1.43), (1.48, .53, .25, .62*s, -1.42)),
            ("Charcoal", (1.32, .12, .1, .26*s, -1.57), (1.56, .54, .2, .62*s, -1.47),
             (1.76, .23, .11, .95*s, -1.31)),
            ("Charcoal", (.64, .02, .03, 1.36*s, -.89), (1.9, .45, .57, 1.32*s, -.63),
             (2.58, .38, .52, 1.19*s, -.36)),
        ])
        # Swept temple and nape tufts break the outline in profile and from behind.
        for z, y, reach in ((.1, 1.09, 1.03), (.77, .74, 2.07), (1.67, .28, 2.35)):
            pieces.append(("Charcoal", (z, .025, .02, reach*s, y+.63),
                           (z+.87, .55, .69, (reach-.51)*s, y),
                           (z+1.47, .31, .42, (reach-.79)*s, y-.21)))
    # Uneven fringe and swept-back crown, each lock tapering to a separate point.
    for i, (x, z, lean) in enumerate([(-1.41, 1.16, .27), (-.95, 1.83, .55), (-.31, 1.29, .69),
                       (.73, 1.76, .24), (1.46, 1.03, -.29)]):
        y = -1.79 + .34*x*x
        pieces.append(("Slate" if i == 2 else "Charcoal", (z, .015, .02, x, y),
                       (2.5, .47, .47, x+lean*.44, y+.25),
                       (3.19, .45, .51, x*.65+lean, y+.96),
                       (3.53, .11, .14, x*.49+lean, y+1.74)))
    for i, (x, y, z) in enumerate([(-2.39, .87, 3.33), (-1.55, 1.87, 3.98), (-.68, 1.11, 4.55),
                    (.49, 2.52, 3.68), (1.4, 1.47, 4.16), (2.38, .82, 3.33)]):
        pieces.append(("Slate" if i == 2 else "Charcoal", (2.14, .78, .81, x*.42, y*.12),
                       (2.91, .72, .82, x*.59, y*.41), (z, .012, .012, x, y)))
    # One narrow, continuous glint survives the low-resolution camera.
    pieces.append(("Ivory", (2.12, .02, .02, -.14, -1.93),
                   (2.67, .22, .21, .12, -1.81), (3.15, .16, .19, .45, -1.27),
                   (3.52, .02, .02, .68, -.41)))
    # Scale around the neck so the larger face stays above the scarf.
    head = part("Fringe", chest, (0, -.32, 4.28), *pieces)
    head.scale = (1.22, 1.18, 1.19)
    return head


def build_body(root):
    chest = part("High collar jacket", root, (0, 0, 0),
        ("Charcoal", (-.66, 1.72, 1.01), (.48, 1.42, .86), (1.29, 1.33, .85),
         (2.88, 1.89, 1.13), (3.39, 2.03, 1.11), (3.81, 1.75, .9), (4.11, .76, .67)),
        ("Slate", (-.11, 1.57, .99), (.25, 1.52, .96)),
        ("Ivory", (-.07, .37, .1, -.32, -.97), (.23, .34, .12, -.32, -.96)),
        ("Slate", (.24, .12, .12, .57, -.82), (2.86, .14, .13, .06, -1.12),
         (3.92, .33, .12, -.78, -.92)),
        ("Skin", (3.8, .66, .64), (4.92, .72, .71)),
        ("Crimson", (3.16, .33, .29, -.25, -1), (3.78, 1.51, 1.25),
         (4.08, 1.58, 1.32), (4.59, 1.29, 1.04, 0, .16)),
        ("CrimsonEdge", (3.97, 1.56, 1.33), (4.14, 1.55, 1.31, 0, -.05)))
    scarf = part("Silk", chest, (-.79, 1.01, 4.02),
        ("Crimson", (-2.62, .43, .14, -.68, .79), (-1.32, .62, .18, -.4, .77),
         (.16, .53, .33)),
        ("Crimson", (-3.81, .02, .04, .83, 1.74), (-2.62, .41, .15, .41, 1.58),
         (-.64, .39, .21, .29, .66), (.16, .36, .28)))
    tail = part("Silk tip", scarf, (-.68, .79, -2.52),
        ("Crimson", (-3.71, .02, .02, -1.47, 1.51), (-2.28, .54, .11, -.69, 1.22),
         (-1.12, .57, .15, -.31, .36), (.16, .44, .15)))
    return chest, build_head(chest), scarf, tail


def add_fang(mesh, side):
    # A broad red plane and a hot pink facet on both faces. Mirror the
    # silhouette without reversing the winding of the cross sections.
    sections = []
    for z, inner, ridge, outer, depth in [
        (-7.70, 2.67, 2.70, 2.74, .03), (-6.28, .71, 1.24, 1.81, .14),
        (-4.86, -.24, .52, 1.49, .19), (-4.32, -.41, .38, 1.70, .22),
        (-3.96, -.50, .31, 1.32, .23), (-2.39, -.78, .16, 1.15, .22),
        (-1.02, -.59, .12, .78, .17),
    ]:
        sections.append([(side*outer, 0, z), (side*ridge, side*depth, z),
                         (side*inner, 0, z), (side*ridge, -side*depth, z)])
    mesh.loft(sections, "Crimson", "CrimsonEdge")


def build_limbs(root, chest, s):
    side = "Left " if s < 0 else "Right "
    arm = part(side+"sleeve", chest, (s*1.98, 0, 3.36),
        ("Charcoal", (-2.54, .44, .48), (-1.86, .54, .57), (-.63, .71, .74),
         (.09, .69, .73), (.48, .46, .51), (.59, .25, .29)),
        ("Slate", (-1.24, .68, .7), (-.89, .73, .76)),
        ("Slate", (-2.21, .58, .61), (-1.98, .62, .64)))
    elbow = part(side+"bracer", arm, (0, 0, -2.43),
        ("Skin", (-2.21, .36, .41), (-1.02, .51, .58), (-.41, .58, .63), (.23, .45, .51)),
        ("Charcoal", (-2.26, .46, .49), (-1.62, .51, .57), (-.84, .61, .66)),
        ("Ivory", (-1.92, .53, .55), (-1.71, .54, .59)))
    hand = ("Charcoal", (-.56, .39, .41), (-.12, .54, .56), (.37, .5, .49), (.57, .37, .35))
    if alternate:
        wrist = part(side+"fang", elbow, (0, 0, -2.24), hand, fang=s)
    else:
        wrist = part(side+"fang", elbow, (0, 0, -2.24),
            hand,
            ("Slate", (-.95, .24, .24), (1.21, .24, .24)),
            ("Crimson", (.79, .37, .36), (1.24, .35, .29, .08*s), (1.86, .02, .02, .55*s)),
            # Hooked silhouette, with a different crest on each hand.
            ("Charcoal", (-3.66, .03, .04, .08*s), (-2.31, .94, .68, .02*s),
             (-1.57, 1.27, .65), (-.88, 1.34, .51), (-.62, .57, .33)),
            ("Charcoal", (-1.59, .54, .31, .86*s), (-.77, .44, .31, 1.22*s),
             (.46, .025, .02, 1.74*s)),
            ("Charcoal", (-1.63, .51, .28, -.74*s), (-.86, .42, .36, -1.02*s),
             (.08, .03, .02, -1.26*s)),
            ("Ivory" if s > 0 else "CrimsonEdge", (-3.59, .04, .06, .18*s),
             (-2.01, .63, .79, -.11*s), (-1.41, .74, .82), (-.94, .09, .42, .19*s)),
            ("Ivory" if s > 0 else "Crimson", (-2.92, .04, .05, .96*s),
             (-1.77, .62, .68, .65*s), (-1.35, .18, .34, .43*s)),
            fang=s)
    thigh = part(side+"thigh", root, (.87*s, 0, 0),
        ("Charcoal", (-3.26, .48, .54), (-2.24, .61, .68), (-.94, .79, .86), (.4, .8, .81)),
        ("Slate", (-1.83, .72, .78), (-1.54, .75, .82)))
    shin = part(side+"shin", thigh, (0, 0, -3.09),
        ("Charcoal", (-3.13, .47, .52), (-2.29, .46, .52), (-1.02, .61, .73),
         (-.37, .58, .64), (.35, .49, .56)),
        ("Slate", (-2.69, .51, .58), (-2.42, .52, .58)),
        ("Slate", (-1.19, .63, .76), (-.97, .65, .76)))
    foot = part(side+"boot", shin, (0, 0, -2.95),
        ("Slate", (-.7, .63, 1.19, 0, -.49), (-.49, .68, 1.25, 0, -.49)),
        ("Charcoal", (-.51, .68, 1.26, 0, -.49), (-.16, .65, 1.18, 0, -.46),
         (.12, .57, .8, 0, -.17), (.49, .5, .57)))
    return arm, elbow, wrist, thigh, shin, foot


def rotate(obj, pitch=0, roll=0, yaw=0):
    obj.rotation_euler = tuple(map(radians, (pitch, roll, yaw)))


# Shoulder pitch, spread, yaw, elbow flexion and wrist pitch, in degrees.
# Three-angle poses carry the blades low, alongside the legs.
REST = (6, -8, 12, (10, 12, 28), (1, 13, 32), 19, 23, 5, 16)


def pose(body, left, right, lead, bend, trail, flex):
    return (*body, left, right, lead, bend, trail, flex)


def key(frame, stance, bank, shift, flick, delays):
    pitch, twist, wind, left, right, *legs = stance
    rotate(chest, pitch, bank, twist)
    if outfit:
        rotate(head, -pitch*.86-25, -bank*.7, -twist*.59+4)
        rotate(scarf, wind*.4, -bank*.56-15, -twist*.85+17.5-wind*.91)
        rotate(tail, flick*.34, flick*.68+bank*.35-2, -twist*.27-flick*.37)
    else:
        rotate(head, -pitch*.86-21, -bank*.7, -twist*.74)
        rotate(scarf, min(wind, 58-pitch), -bank+9, -twist*.85+12)
        rotate(tail, flick*.72, bank*.8+8, -twist*.55)
    heights = []
    for i, (s, angles) in enumerate(((-1, left), (1, right))):
        arm, elbow, wrist, thigh, shin, foot = limbs[i]
        if len(angles) == 2:
            azimuth, elevation = angles
            aim = Euler((radians(-90-elevation), 0, radians(azimuth))).to_matrix()
            arm.rotation_euler = (chest.rotation_euler.to_matrix().transposed() @ aim).to_euler()
            rotate(elbow)
            # Counter the fang's curved tip so it continues the forearm line.
            rotate(wrist, 0, s*(18 if outfit else 19))
        elif len(angles) == 3:
            swing, spread, curl = angles
            if outfit:
                swing += s*4-2
                spread *= .725
            rotate(arm, swing, -s*spread)
            rotate(elbow, -curl)
            # Keep the long, curved tips beside the shins, pitched forward
            # enough to clear the floor as the shoulders roll.
            forearm = (chest.rotation_euler.to_matrix() @ arm.rotation_euler.to_matrix()
                       @ elbow.rotation_euler.to_matrix())
            if outfit:
                # Shorter blades can hang down and out in a relaxed grip.
                carry_angles = (9, 7, 18) if s < 0 else (2, -6, -9)
                carry = Euler(tuple(map(radians, carry_angles))).to_matrix()
            else:
                # Fan the alternate pair out to show the blade faces in front view.
                spread_angle = 22 if alternate else 0
                carry = (Euler((0, 0, radians(s*spread_angle))).to_matrix()
                         @ Euler((radians(-67 if alternate else -57), 0, 0)).to_matrix()
                         @ Euler((0, 0, radians(-s*(50 if alternate else 90)))).to_matrix()
                         @ Euler((0, radians(s*19), 0)).to_matrix())
            # Stay on the same side of the Euler seam as the torso twists.
            reference = Euler((0, 0, radians(-s*90)))
            wrist.rotation_euler = (forearm.transposed() @ carry).to_euler("XYZ", reference)
        else:
            swing, spread, yaw, curl, blade = angles
            rotate(arm, swing, -s*spread, yaw)
            rotate(elbow, -curl)
            rotate(wrist, blade, -s*27)
        hip, knee = legs[2*i:2*i+2]
        # Shift the hips over the supporting leg, countering at the ankle.
        abduction = -s*(5 if outfit else 9) + shift*9
        rotate(thigh, -hip, abduction)
        rotate(shin, knee)
        foot.rotation_euler = (thigh.rotation_euler.to_matrix() @
                               shin.rotation_euler.to_matrix()).transposed().to_euler()
        if outfit:
            foot.rotation_euler = (foot.rotation_euler.to_matrix()
                                   @ Euler((0, 0, radians(s*19))).to_matrix()).to_euler()
        heights.append(sole_height + cos(radians(abduction)) * (
            thigh_length*cos(radians(hip)) + shin_length*cos(radians(knee-hip))))
    root.location = (shift*root.scale.x, 0, max(heights)*root.scale.z)
    for obj in joints:
        obj.keyframe_insert(data_path="location" if obj == root else "rotation_euler",
                            frame=frame + delays.get(obj, 0))


def clip(name, keys, lag=1):
    # Auto-clamped Bezier handles ease through breakdowns without overshooting
    # joint limits. Lead with the core, then catch up at the blade and cloth.
    delays = {scarf: lag, tail: 2*lag}
    for _, elbow, wrist, *_ in limbs:
        delays[elbow] = lag*.5
        delays[wrist] = lag*.35
    for obj in joints:
        obj.animation_data_create()
        obj.animation_data.action = bpy.data.actions.new(name+" "+obj.name)
    for frame, stance, bank, shift, flick in keys:
        key(frame, stance, bank, shift, flick, delays if 0 < frame < keys[-1][0] else {})
    if outfit:
        # Keep the support foot on the floor between the authored keys.
        # The hip path is nonlinear during a weight transfer (especially Dash).
        # The game still owns the jump arc and the bank of the Flip.
        shoes = [leg[-1] for leg in limbs]
        for frame in range(keys[-1][0]+1):
            scene.frame_set(frame)
            contact = min((shoe.matrix_world @ v.co).z
                          for shoe in shoes for v in shoe.data.vertices)
            root.location.z -= contact
            root.keyframe_insert(data_path="location", index=2, frame=frame)
    for obj in joints:
        anim = obj.animation_data
        action = anim.action
        anim.action = None
        track = anim.nla_tracks.new()
        track.name = name
        track.strips.new(name, 0, action)
        track.mute = True


# Keys carry a pose, torso bank, lateral weight shift and scarf-tip bend.
START = (0, REST, -3, .12, -9)
END = (60, *START[1:])


def locomotion():
    inhale = pose((4, -10, 15), (9, 13, 29), (0, 14, 33), 17, 20, 4, 14)
    settle = pose((7, -7, 10), (11, 12, 28), (2, 13, 31), 20, 25, 6, 18)
    clip("Idle", [START, (46, inhale, -1, .19, 3), (92, settle, -3, .09, -11),
                  (120, *START[1:])], lag=5)

    # A quiet upper body over low steps, with a small opposing arm swing.
    front, back = (-8, 13, 32), (21, 12, 23)
    stride = pose((8, -8, 18), back, front, 28, 12, -16, 15)
    down = pose((10, -6, 21), (19, 12, 24), (-6, 13, 33), 29, 37, -12, 36)
    passing = pose((8, 1, 17), (8, 13, 27), (4, 13, 30), 9, 18, 14, 47)
    rise = pose((7, 6, 15), front, back, -9, 9, 30, 34)

    def mirror(p):
        pitch, twist, wind, left, right, a, b, c, d = p
        return pose((pitch, -twist, wind), right, left, c, d, a, b)

    half = [(0, stride, 1, -.04, 3), (4, down, -2, -.14, -6),
            (9, passing, -2, -.21, 0), (14, rise, 0, -.12, 6)]
    clip("Walk", half + [(f+18, mirror(p), -b, -x, flick) for f, p, b, x, flick in half]
         + [(36, *half[0][1:])])


def extended(side, azimuth, elevation=0):
    # Aim in character space so leaning into a strike doesn't dip the blade.
    return (side*azimuth, elevation)


def melee():
    # Negative azimuth reaches across the body. The torso leads the release
    # through frame 20, then the shoulder takes the blade beyond the flank.
    for side, name in ((1, "Slash"), (-1, "Return"), (0, "Cross")):
        def sweep(frame, angle, twist, lean, bank, shift, legs, wind, flick):
            arms = []
            for hand in (-1, 1):
                if side == 0:
                    arms.append(extended(hand, angle, hand*12))
                elif hand == side:
                    arms.append(extended(hand, angle, 3*hand))
                else:
                    arms.append((16, 24, 47))
            if side < 0:
                legs = (*legs[2:], *legs[:2])
            return (frame, pose((lean, side*twist, wind), *arms, *legs),
                    bank*side, shift*side, flick)

        load, plant = (22, 56, 49, 68), (53, 65, 8, 46)
        clip(name, [START,
            sweep(10, -69, -40, 23, -8, -.46, load, 19, -23),
            sweep(17, -69, -40, 23, -8, -.46, load, 24, -14),
            sweep(20, -38, -16, 25, -3, -.14, (39, 64, 28, 55), 42, 4),
            sweep(23, 6, 9, 21, 3, .18, plant, 51, 15),
            sweep(28, 90, 36, 20, 9, .47, plant, 55, 24),
            sweep(31, 104, 42, 21, 11, .54, plant, 48, 11),
            sweep(42, 104, 42, 21, 11, .54, plant, 32, -8),
            (52, pose((16, side*13, 24), (8, 36, -21, 38, -7),
                      (8, 36, 21, 38, -7), 31, 42, 16, 34), 2*side, .16, -17), END])


def acrobatics():
    crouch = (32, 0, 34, extended(-1, 36, -21), extended(1, 36, -21), 57, 78, 42, 76)
    wide = (extended(-1, 90), extended(1, 90))
    # Lift the knees inside the spinning blades. Land left foot forward,
    # right knee down, right hand low and the other arm trailing behind.
    landing = pose((53, -24, 8), (36, 44, -33, 18, 5), (-51, 22, 12, 14, -85),
                   82, 98, 2, 102)
    # The right hand gathers the charge overhead, then drives it into the
    # seal. Match the first crouch of Flip at the handoff to free fall.
    reach = pose((-7, -18, 30), (18, 32, 54), extended(1, 12, 61), 24, 35, 9, 18)
    clip("Channel", [START,
        (7, pose((13, -12, 21), (12, 24, 42), extended(1, 70, 5), 26, 34, 13, 26), -3, -.10, 5),
        (16, reach, -5, -.11, 14),
        (32, pose((-10, -21, 43), (21, 36, 57), extended(1, 15, 70), 22, 32, 9, 18), -5, -.12, 22),
        (37, pose((9, -5, 48), (22, 47, 43), extended(1, 24, 26), 38, 55, 24, 46), -2, -.20, 12),
        (42, pose((39, 8, 24), extended(-1, 62, 5), extended(1, 22, -50), 65, 92, 48, 85), 5, -.32, -25),
        (48, crouch, -6, -.28, -18)], lag=.5)
    clip("Flip", [START, (2.4, crouch, -6, -.28, -18),
        (5, pose((9, -15, 36), *wide, 42, 55, -12, 38), -4, 0, -26),
        (11, pose((13, 0, 52), *wide, 94, 129, 58, 112), 0, 0, 21),
        (16, pose((9, 12, 48), *wide, 78, 105, 33, 96), 3, 0, 11),
        (20, pose((33, -14, 25), (22, 52, -38, 21, -6), (-44, 27, 8, 20, -53),
                  68, 84, 9, 81), 9, -.15, 22),
        (24, landing, 9, -.38, 31), (34, landing, 8, -.36, -14),
        (42, pose((36, -21, 15), (26, 48, -19, 29, 4), (-24, 25, 7, 34, -22),
                  64, 81, 18, 68), 7, -.19, -22),
        (54, pose((8, -14, 7), (-12, 27, 62), (-12, 27, 62), 25, 28, 11, 19), -2, .1, -8), END], lag=.5)

    # Stay planted while coiling. The root only travels on frames 20–36
    # (EaseFunction::Dash). Hold the cut while the scarf catches up.
    load = pose((34, -42, 12), extended(-1, -38, 0 if alternate else -3), extended(1, -61, 0 if alternate else -2), 71, 94, 35, 91)
    launch = pose((57, -14, 6), extended(-1, 4, -10), extended(1, 12, 4), 72, 96, -31, 22)
    release = pose((32, 31, 25), extended(-1, 68, -14), extended(1, 112, 6), 8, 60, 67, 49)
    recovery_left, recovery_right = (-6, -6) if alternate else (-21, -17)
    clip("Dash", [START, (11, load, -9, -.46, -26), (20, load, -9, -.46, -12),
        (27, launch, -5, -.18, 15), (36, release, 9, .47, 28),
        (41, release, 9, .47, 8), (50, release, 9, .47, -16),
        (53, pose((21, 14, 23), extended(-1, 41, recovery_left), extended(1, 48, recovery_right),
                  16, 43, 42, 47), 5, .28, -15),
        (56, pose((16, 8, 20), (-16, 23, 60), (-16, 23, 60), 20, 33, 31, 43),
         3, .23, -14), END], lag=1)


bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.context.preferences.filepaths.save_version = 0
scene = bpy.context.scene
scene.render.fps = 60
scene.frame_start = 0
scene.frame_end = 120
root = bpy.data.objects.new("Rogue", None)
bpy.context.collection.objects.link(root)
if outfit:
    (chest, head, scarf, tail), limbs = outfit["build"](root, blades["weapon"])
    # Scale from the soles, with a little extra height under the 35° camera.
    size = 1.29
    root.scale = (size, size, size*1.04)
else:
    palette = material_palette()
    chest, head, scarf, tail = build_body(root)
    limbs = [build_limbs(root, chest, s) for s in (-1, 1)]
joints = [root, chest, head, scarf, tail, *limbs[0], *limbs[1]]
locomotion()
melee()
acrobatics()
for obj in joints:
    obj.animation_data.nla_tracks["Idle"].mute = False
scene.frame_set(0)
for screen in bpy.data.screens:
    for area in screen.areas:
        if area.type == "VIEW_3D":
            space = area.spaces.active
            space.shading.color_type = "TEXTURE" if outfit else "MATERIAL"
            if outfit:
                space.shading.light = "FLAT"
            space.shading.show_specular_highlight = False
            space.overlay.show_overlays = False
            view = space.region_3d
            view.view_perspective = "ORTHO"
            direction = (-.29, -1, .52) if outfit else (.55, -1, .82)
            view.view_rotation = Vector(direction).to_track_quat("Z", "Y")
            view.view_location = (0, 0, 8.5*size if outfit else 8.25)
            view.view_distance = 26*size if outfit else 26
for obj in joints:
    for track in obj.animation_data.nla_tracks:
        track.mute = False
bpy.ops.export_scene.gltf(
    filepath=str(OUTPUT / f"{model}.glb"), export_format="GLB",
    export_animation_mode="NLA_TRACKS", export_yup=True, export_texcoords=bool(outfit))

# Save the artist's scene in Idle, with the portrait camera outside the GLB.
for obj in joints:
    for track in obj.animation_data.nla_tracks:
        track.mute = track.name != "Idle"
scene.frame_set(0)
if outfit:
    outfit["setup_studio"](scene, head, size)
bpy.ops.wm.save_as_mainfile(filepath=str(OUTPUT / f"{model}.blend"))

if alternate:
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.object.delete()
    for side, name in [(-1, "Bloodthorn"), (1, "Ashen")]:
        mesh = Mesh()
        blades["weapon"](mesh, side)
        obj = mesh.create(name, palette, None)
        blades["finish"](obj)
        blades["display_pose"](obj, side)
    for screen in bpy.data.screens:
        for area in screen.areas:
            if area.type == "VIEW_3D":
                view = area.spaces.active.region_3d
                view.view_rotation = Vector((0, -1, 0)).to_track_quat("Z", "Y")
                view.view_location = (0, 0, 0)
                view.view_distance = 18
    bpy.ops.wm.save_as_mainfile(filepath=str(OUTPUT / "bloodthorn_ashen.blend"))
    bpy.ops.export_scene.gltf(
        filepath=str(OUTPUT / "bloodthorn_ashen.glb"), export_format="GLB",
        export_animations=False, export_yup=True, export_texcoords=False)

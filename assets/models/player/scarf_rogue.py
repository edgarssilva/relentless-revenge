"""Model for build_rogue.py -- --scarf. Blender axes are +Z up and -Y forward.

Each joint is a single mesh. UVs point to the middle row of the packed
palette in the GLB. The game selects the row with its directional light.
"""
from math import cos, sin, tau

import bmesh
import bpy
from mathutils import Vector

# Only Blender shows these. The game paints the same columns from assets/colors.yaml.
# Each column is shadow, local color, light. The short ramps overlap so a
# sleeve and its creases read as one mass at ~65 pixels per character.
RAMPS = {
    "ink":      (0x0C0D15, 0x12131E, 0x1C1D2A),
    "shade":    (0x0E0F19, 0x181A26, 0x252A37),
    "hair":     (0x0E101B, 0x232836, 0x3D4352),
    "lock":     (0x10121F, 0x343B4C, 0x474F5F),
    "sheen":    (0x374051, 0x667086, 0x99A2B0),
    "shadow":   (0x361F24, 0x814333, 0xB87352),
    "knee":     (0x292D3D, 0x464E60, 0x656D80),
    "fleece":   (0x171924, 0x404656, 0x545F73),
    "fold":     (0x11131E, 0x292D3D, 0x41495B),
    "seam":     (0x12131E, 0x1B1E2C, 0x34394B),
    "denim":    (0x11131E, 0x303340, 0x525767),
    "glint":    (0x41495B, 0x7D8594, 0xAAB4C8),
    "scarf":    (0x481C2C, 0x852D3C, 0x9E3949),
    "wine":     (0x200E1C, 0x341324, 0x501D2E),
    "garnet":   (0x572131, 0x933444, 0xA94151),
    "skin":     (0x995841, 0xE2A37D, 0xFFC9A3),
    "linen":    (0x857368, 0xC9B89E, 0xF1E0C6),
    "binding":  (0x392D31, 0x68534E, 0x9E8D80),
    "blade":    (0x161723, 0x232836, 0x313949),
    "spine":    (0x30374A, 0x47546C, 0x626F89),
    "blood":    (0x8E1D32, 0xD23549, 0xED4753),
    "ember":    (0xE53B4E, 0xFF715F, 0xFFA18C),
    "frost":    (0x6984CD, 0x98B7FB, 0xBEDDFF),
    "steel":    (0x626C80, 0xA3ADBE, 0xD4DBDE),
    "silver":   (0xBAC3D2, 0xDCE4E7, 0xF4F4ED),
}

THIGH = 3.65
SHIN = 3.45
SOLE = .68


def palette_material():
    image = bpy.data.images.new("Scarf rogue • shadow / body / light", len(RAMPS), 3, alpha=False)
    # Blender stores the first row at the bottom, PNG stores it at the top.
    pixels = []
    for row in (2, 1, 0):
        for ramp in RAMPS.values():
            pixels.extend(((ramp[row] >> shift) & 255) / 255 for shift in (16, 8, 0))
            pixels.append(1.)
    image.pixels[:] = pixels
    image.pack()
    material = bpy.data.materials.new("Rogue palette")
    nodes = material.node_tree.nodes
    surface = nodes.get("Principled BSDF")
    surface.inputs["Roughness"].default_value = 1.
    tex = nodes.new("ShaderNodeTexImage")
    tex.image = image
    tex.interpolation = "Closest"
    tex.location = (-460, 300)
    material.node_tree.links.new(tex.outputs["Color"], surface.inputs["Base Color"])
    nodes.active = tex
    return material


def section(z, w, d, x=0, y=0, tilt=0, slope=0, sides=12):
    """Horizontal ellipse with a sloping hem or binding."""
    result = []
    for i in range(sides):
        u, v = cos(i*tau/sides), sin(i*tau/sides)
        result.append((x + w*u, y + d*v, z + tilt*u + slope*v))
    return result


class Piece:
    def __init__(self):
        self.vertices = []
        self.faces = []
        self.colors = []
        self.soft = []

    def face(self, indices, color, soft=False):
        self.faces.append(tuple(indices))
        self.colors.append(color)
        self.soft.append(soft)

    def loft(self, rings, color, soft=True):
        """Close a series of rings, optionally painting each facet separately."""
        size = len(rings[0])
        base = len(self.vertices)
        self.face(reversed(range(base, base+size)), color if isinstance(color, str) else color[0])
        for i, ring in enumerate(rings):
            assert len(ring) == size
            self.vertices.extend(ring)
            if i == 0:
                continue
            for j in range(size):
                a, b = base+j, base+(j+1) % size
                self.face((a, b, b+size, a+size), color if isinstance(color, str) else color[j], soft)
            base += size
        self.face(range(base, base+size), color if isinstance(color, str) else color[0])

    def form(self, color, *rows, soft=True):
        self.loft([section(*row) for row in rows], color, soft)

    def sweep(self, color, *rows, across=(1, 0, 0), sides=8, soft=True):
        """Cross sections perpendicular to a bent strand, piping or drawstring."""
        centers = [Vector(row[:3]) for row in rows]
        rings = []
        axis = Vector(across)
        for i, (x, y, z, w, d) in enumerate(rows):
            tangent = (centers[min(i+1, len(rows)-1)] - centers[max(0, i-1)]).normalized()
            depth = tangent.cross(axis).normalized()
            axis = depth.cross(tangent).normalized()
            assert axis.length > .99
            rings.append([centers[i] + w*cos(j*tau/sides)*axis + d*sin(j*tau/sides)*depth
                          for j in range(sides)])
        self.loft(rings, color, soft)

    def joint(self, name, parent, pivot):
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(self.vertices, [], self.faces)
        mesh.materials.append(bpy.data.materials["Rogue palette"])
        uv = mesh.uv_layers.new(name="Paint")
        columns = {color: (i+.5)/len(RAMPS) for i, color in enumerate(RAMPS)}
        for poly, color, soft in zip(mesh.polygons, self.colors, self.soft, strict=True):
            poly.use_smooth = soft
            for loop in poly.loop_indices:
                uv.data[loop].uv = (columns[color], .5)
        # The two sides and swept sections can have opposite winding.
        bm = bmesh.new()
        bm.from_mesh(mesh)
        bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
        assert all(e.is_manifold for e in bm.edges), name
        bm.to_mesh(mesh)
        bm.free()
        mesh.update()
        obj = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(obj)
        obj.parent = parent
        obj.location = pivot
        return obj


def head(chest):
    h = Piece()
    # Angular jaw almost lost in the cast shadow of the bangs.
    h.form("shade", (.03, .32, .35, 0, -.62), (.25, .75, .66, 0, -.45),
           (.68, 1.06, .98, 0, -.23), (1.21, 1.22, 1.19, 0, -.1),
           (1.96, 1.28, 1.23), (2.53, 1.03, .97))
    h.form("ink", (.94, .94, .65, 0, -.66), (1.32, 1.23, .95, 0, -.48),
           (2.14, 1.27, 1.1, 0, -.36))
    for s in (-1, 1):
        h.form("shadow", (.7, .07, .14, s*1.1, -.06), (.93, .22, .25, s*1.19, -.04),
               (1.33, .24, .26, s*1.24, .01), (1.53, .14, .11, s*1.27, .04))
    # Close-cropped at the nape, wider and flatter across the crown.
    h.form("shade", (.37, .57, .41, 0, .6), (.82, 1.11, .8, 0, .53),
           (1.48, 1.43, 1.04, 0, .51), (2.4, 1.44, 1.36, 0, .26), (3.09, 1.15, 1.17))
    h.form("hair", (1.57, 1.45, 1.3, 0, .19), (2.38, 1.59, 1.59, -.05, .09),
           (2.97, 1.37, 1.31, -.05, .15), (3.38, .92, .92, -.08, .27),
           (3.56, .34, .48, -.07, .41))
    # A long off-centre fringe hides one eye. Each point has a curved ridge.
    for x, z, sweep, color in [(-1.35, 1.16, .49, "hair"), (-.96, 1.41, .67, "lock"),
                               (-.74, .89, .86, "hair"), (-.24, 1.21, .86, "lock"),
                               (.61, 2.04, .27, "hair"), (1.39, 1.53, -.16, "hair")]:
        y = -1.65 + .36*x*x
        h.sweep(color, (x, y, z, .022, .025), (x+.26*sweep, y-.04, max(2.07,z+.21), .355, .25),
                (x+.63*sweep, y+.22, 2.67, .51, .38), (x*.74+sweep, y+.76, 3.13, .46, .32),
                (x*.52+.38*sweep, .28, 3.39, .23, .18))
    # Unbalanced, windswept tufts. Keep a single readable outer contour.
    for s in (-1, 1):
        for x, y, z, base in [(1.48, .72, .64, 1.61), (2.12, .92, 1.49, 1.98),
                               (2.07, .73, 2.39, 2.44), (1.79, .94, 3.38, 2.78)]:
            h.sweep("hair", (.78*s, .06, base, .5, .38),
                    ((x-.48)*s, y*.49, base+.06, .58, .48),
                    (x*s - .24, y, z+.1*s, .031, .031), across=(0, 1, 0))
    for i, x in enumerate([-1.26, -.59, .25, 1.0]):
        h.sweep("hair", (x*.49, .24, 2.18, .63, .49),
                (x*.86, .97, 2.64, .62, .52), (x-.2, 1.47, 2.37, .49, .41),
                (x-.39, 1.76, 1.28+(i % 2)*.34, .02, .02))
    for x, y, z in [(-2.05, .37, 3.75), (-.97, .29, 4.42), (.87, .59, 4.13)]:
        h.sweep("hair", (x*.46+.4, .02, 2.63, .57, .63),
                (x*.5+.15, y*.55, 3.24, .54, .52), (x*.74, y*.8, z-.28, .31, .29), (x, y, z, .03, .028))
    # Hard chips of light sit on the outer arc, clear of the face.
    h.sweep("sheen", (-1.5, -.72, 2.92, .09, .09), (-1.04, -.8, 3.19, .62, .35),
            (-.69, -.68, 3.4, .59, .36), (-.23, -.42, 3.62, .11, .13),
            across=(0, 1, 0))
    h.sweep("sheen", (-.41, -1.32, 3.05, .045, .078), (-.25, -1.24, 3.15, .16, .18),
            (.036, -1.06, 3.25, .05, .058), across=(0, 1, 0))
    fringe = h.joint("Fringe", chest, (0, -.21, 5.12))
    fringe.scale = (.875, .77, .84)
    return fringe


def body(root):
    b = Piece()
    # Relaxed fleece. The broad planes and darker side seams do most of
    # the drawing. A ribbed hem sits under the gathered waist.
    b.form("fold", (-.24, 1.28, .82), (.19, 1.44, .9), (.5, 1.32, .91))
    b.form("seam", (.13, 1.46, .95, 0, 0, .04), (.42, 1.5, .99, 0, 0, -.05))
    b.form(["fold", "fold", "fleece", "fleece", "fleece", "fold",
            "fold", "fleece", "fleece", "fleece", "fleece", "fold"],
           (.25, 1.45, .97, 0, 0, -.08), (.58, 1.59, 1.04, .02, 0, .06),
           (1.39, 1.36, .86, -.03), (2.18, 1.38, .92),
           (3.4, 1.61, 1.05), (3.96, 1.75, .91), (4.28, 1.39, .75),
           (4.61, .68, .59))
    # Front pouch with dark slanted openings, and two cotton cords.
    b.form("fold", (.44, 1.15, .41, 0, -.7), (.63, 1.22, .45, 0, -.69),
           (1.45, .66, .32, 0, -.72), (1.55, .54, .23, 0, -.76))
    b.form("fleece", (.54, 1.06, .33, 0, -.85), (.77, 1.04, .3, 0, -.85),
           (1.38, .58, .25, 0, -.82))
    for s in (-1, 1):
        b.sweep("seam", (s*.52, -.95, 1.5, .065, .05), (s*.78, -.94, 1.07, .081, .06),
                (s*1.14, -.95, .65, .092, .053))
        end = 2.57 - s*.09
        b.sweep("ink", (s*.62, -.87, 4.12, .12, .11), (s*.54, -1.12, 3.58, .12, .098),
                (s*.59, -1.06, end-.09, .12, .10))
        b.sweep("linen", (s*.62, -.91, 4.12, .116, .11), (s*.54, -1.19, 3.58, .12, .108),
                (s*.59, -1.13, end, .12, .112))
        b.form("silver", (end-.02, .087, .08, s*.59, -1.13),
               (end+.19, .092, .08, s*.59, -1.13))
    # Bunched fabric above the pocket and a ribbed bottom edge.
    b.sweep("fold", (1.33, -.29, 1.94, .03, .025), (1.04, -.57, 1.74, .11, .064),
            (.68, -.76, 1.65, .025, .02), across=(0, 0, 1))
    b.sweep("seam", (-1.34, -.34, 1.06, .02, .02), (-1.08, -.62, 1.33, .09, .069),
            (-.85, -.71, 1.76, .012, .012), across=(0, 0, 1))
    b.form("seam", (-.19, 1.34, .87), (-.12, 1.42, .94, 0, 0, -.035),
           (-.01, 1.4, .91, 0, 0, -.012))
    # Folded hood at the back. A curved lip makes a deep, quiet recess.
    b.form("fold", (2.56, .34, .18, 0, .89), (2.91, .86, .31, 0, 1.0),
           (3.76, 1.41, .65, 0, .76), (4.24, 1.32, .53, 0, .68))
    b.form("fleece", (3.16, .43, .23, 0, 1.29), (3.44, 1.06, .37, 0, 1.18),
           (3.99, 1.39, .42, 0, .93), (4.39, 1.26, .37, 0, .85))
    b.form("shadow", (4., .54, .51), (5.55, .61, .57))
    # The collar has two asymmetric overlapping folds with a deep V.
    def cowl(color, *rows):
        layers = []
        for z, w, d, x, tilt, dip in rows:
            layers.append([(u, v+.07, h - dip*max(0., -v/d)**4)
                           for u, v, h in section(z, w, d, x, 0, tilt, sides=20)])
        b.loft(layers, color)

    cowl("wine", (3.93, 1.17, 1.02, .02, .11, .38), (4.22, 1.55, 1.28, 0, .11, .47),
         (4.67, 1.43, 1.21, 0, .06, .36), (4.92, 1.06, .92, 0, -.07, .18))
    cowl("scarf", (4.01, 1.48, 1.25, 0, .09, .52), (4.26, 1.6, 1.41, 0, .13, .55),
         (4.44, 1.52, 1.32, -.05, .18, .47))
    cowl("wine", (4.4, 1.49, 1.29, 0, .13, .45), (4.52, 1.63, 1.465, 0, -.07, .52),
         (4.78, 1.48, 1.38, 0, -.14, .39))
    cowl("garnet", (4.73, 1.45, 1.31, 0, -.13, .37), (4.87, 1.49, 1.425, .02, -.14, .36),
         (5.02, 1.25, 1.09, .03, -.09, .33), (5.09, .79, .76, 0, -.04, .26))
    b.form("wine", (4.09, .43, .29, -.99, .66), (4.57, .61, .45, -1.17, .73),
           (4.99, .39, .33, -1.09, .63))
    chest = b.joint("Pullover", root, (0, 0, 0))
    scarf, tip = scarf_tail(chest)
    return chest, head(chest), scarf, tip


def scarf_tail(chest):
    # The fork is two layers of cloth, each with a lit ridge and a dark
    # underside. The second joint follows through on the ends of the cuts.
    def ribbon(piece, *rows):
        rings = []
        for x, y, z, w, tilt in rows:
            rings.append([(x, y+f*tilt+d*w, z+f*w) for f, d in
                          [(1, 0), (.7, -.21), (-.35, -.23), (-1, 0),
                           (-.65, .21), (.5, .2)]])
        piece.loft(rings, ["garnet", "scarf", "wine", "wine", "scarf", "garnet"], False)

    a = Piece()
    ribbon(a, (.33, -.03, .14, .36, -.06), (-.38, .26, -.05, .42, -.14),
           (-1.02, .62, -.17, .42, -.18), (-1.73, .86, .01, .51, .01),
           (-2.32, .94, .08, .55, .22))
    root = a.joint("Scarf", chest, (-1.09, .76, 4.41))
    b = Piece()
    ribbon(b, (.25, -.04, .02, .49, .15), (-.34, .15, .0, .59, .25),
           (-.95, .46, -.2, .47, .11), (-1.46, .56, -.18, .34, -.04),
           (-2.01, .66, -.24, .025, -.01))
    ribbon(b, (.16, -.09, -.12, .37, .1), (-.55, .14, -.49, .39, .05),
           (-1.16, .43, -1.46, .45, -.06), (-1.72, .62, -1.95, .4, -.08),
           (-2.25, .74, -2.95, .023, 0))
    ribbon(b, (.07, .05, -.13, .34, .07), (-.6, .32, -.88, .37, -.19),
           (-.83, .51, -1.88, .034, 0))
    tip = b.joint("Scarf tip", root, (-2.21, .94, .08))
    root.scale.x = .86
    return root, tip


def dagger(wrist, side, weapon):
    # Reuse the held Set 02.1 profiles and their exact palm-to-tip axes.
    # A separate child lets the game roll the blade without rolling the hand.
    metal = {
        "Charcoal": "blade", "Slate": "spine", "Ice": "frost", "Ivory": "silver",
        "Crimson": "blood", "CrimsonEdge": "ember",
    }
    blade = Piece()
    weapon(blade, side, held=True)
    blade.colors = [metal[c] for c in blade.colors]
    blade.soft = [False] * len(blade.faces)
    for i, v in enumerate(blade.vertices):
        p = Vector(v) * .625
        # The study has long pommels. Shorten only the portion above the
        # fist and turn the ferrule forward to keep it clear of the wraps.
        if p.z > 0:
            p.x = .55*p.x - .185*side*p.z
            p.y -= .37*p.z
            p.z *= .54
        blade.vertices[i] = p
    blade.joint("Bloodthorn" if side < 0 else "Ashen", wrist, (0, 0, 0))


def arm(chest, s, side, weapon):
    a = Piece()
    # Full sleeve with a cut of light at the shoulder and two gathered
    # folds at the elbow. The inside of the sleeve stays in shadow.
    sleeve = ["fleece"] * 12
    for j in ([11, 0] if s < 0 else [5, 6, 7]):
        sleeve[j] = "seam"
    a.form(sleeve, (-2.31, .55, .61), (-1.79, .65, .71),
           (-1.31, .6, .63), (-.52, .66, .72), (.04, .69, .75),
           (.39, .53, .59, -.09*s, 0, -.11*s), (.58, .29, .41, -.23*s))
    a.form("glint" if s < 0 else "fleece", (.06, .16, .18, .48*s, -.42, -.14*s),
           (.32, .415, .37, .255*s, -.43, -.15*s), (.52, .28, .23, .11*s, -.33, -.08*s))
    a.form("seam", (-2.39, .52, .58), (-1.96, .76, .823, 0, 0, s*.07, -.16),
           (-1.76, .64, .69, 0, 0, s*.16, -.13))
    a.form("fleece", (-1.84, .64, .71, 0, 0, s*.18, -.13),
           (-1.58, .766, .83, 0, 0, .13*s, -.06), (-1.21, .54, .6, .03*s, 0, -.13*s))
    a.form("fold", (-2.37, .53, .6, 0, 0, -.06*s), (-2.17, .81, .836, 0, -.05, -.13*s),
           (-1.94, .68, .75, .02*s, -.07, -.08*s, -.09))
    a.form("seam", (-2.67, .5, .52), (-2.23, .6, .61))
    a.form("denim", (-2.56, .54, .57), (-2.34, .6, .65, 0, 0, .11*s))
    shoulder = a.joint(side+"sleeve", chest, (s*1.55, 0, 3.82))
    f = Piece()
    f.form("skin", (-2.29, .28, .34), (-1.16, .37, .41), (-.41, .455, .49),
           (.26, .4, .42))
    f.form("binding", (-1.94, .35, .37), (-1.08, .418, .45), (-.45, .47, .5))
    for z, r, tilt in [(-1.91, .36, -.04), (-1.39, .421, .15), (-.88, .46, .07)]:
        f.form("linen", (z, r, r+.04, 0, 0, tilt*s, -.04),
               (z+.32, r+.055, r+.1, 0, 0, .08*s, .047))
    elbow = f.joint(side+"wraps", shoulder, (0, 0, -2.44))
    hand = Piece()
    hand.form("skin", (-.39, .33, .39), (-.21, .45, .45), (.21, .44, .44),
              (.5, .31, .31))
    for i in range(3):
        hand.form("skin", (-.37+.24*i, .23, .25, s*.105, -.17),
                  (-.25+.24*i, .32, .31, s*.115, -.18),
                  (-.13+.24*i, .26, .28, s*.11, -.16))
    hand.sweep("skin", (-.25*s, -.1, .38, .21, .2), (-.37*s, -.29, .14, .2, .18),
               (-.29*s, -.41, -.09, .12, .11), across=(0, 1, 0))
    wrist = hand.joint(side+"fang", elbow, (0, -.085, -2.26))
    dagger(wrist, s, weapon)
    return shoulder, elbow, wrist


def leg(root, s, side):
    t = Piece()
    pant = ["denim"] * 12
    for j in ([11, 0, 1] if s < 0 else [4, 5, 6]):
        pant[j] = "seam"
    t.form(pant, (-THIGH-.32, .46, .51), (-THIGH+.15, .55, .62),
           (-2.28, .64, .68), (-1.06, .738, .81), (-.39, .77, .87), (.42, .77, .77))
    t.form("fold", (-THIGH-.27, .51, .57), (-THIGH+.18, .59, .63, 0, 0, -.2*s, -.15),
           (-THIGH+.61, .545, .58, 0, 0, .1*s, .1))
    # A dart along the pocket and a single facet on the raised knee.
    t.sweep("seam", (.69*s, -.24, -.25, .073, .09), (.54*s, -.59, -.72, .092, .066),
            (.3*s, -.78, -.96, .04, .05))
    t.form("fleece", (-THIGH-.03, .17, .15, .08*s, -.45, .08*s),
           (-THIGH+.31, .37, .255, .06*s, -.47, .123*s), (-THIGH+.68, .29, .16, .04*s, -.41))
    if s < 0:
        t.form("knee", (-2.41, .09, .1, -.33, -.54),
               (-1.88, .37, .25, -.22, -.56, .15),
               (-1.37, .45, .29, -.08, -.64, .22), (-.85, .18, .16, .14, -.73, .06))
    thigh = t.joint(side+"thigh", root, (s*.748, 0, 0))
    thigh.scale.x = .96
    c = Piece()
    c.form("fold", (-2.47, .41, .45), (-2.12, .46, .51), (-1.2, .54, .65, 0, .079),
           (-.56, .58, .62), (.33, .5, .55))
    c.form("denim", (-1.15, .53, .58, 0, .06, -.28*s), (-.64, .605, .69, 0, 0, .26*s),
           (-.23, .49, .52))
    c.form("denim", (-2.5, .44, .46), (-2.27, .645, .68, 0, 0, -.105*s, -.12),
           (-1.81, .41, .5, 0, .03, .13*s))
    c.form("seam", (-2.63, .39, .44), (-2.29, .45, .48), (-2.2, .413, .444))
    c.form("skin", (-3.63, .31, .31), (-2.49, .356, .398))
    shin = c.joint(side+"cuff", thigh, (0, 0, -THIGH))
    shoe = Piece()
    shoe.form("ink", (-SOLE, .49, 1.03, 0, -.46), (-.49, .555, 1.08, 0, -.46))
    shoe.form("steel", (-.61, .56, 1.083, 0, -.46), (-.33, .61, 1.12, 0, -.46),
              (-.27, .571, 1.09, 0, -.46))
    shoe.form("fold", (-.328, .59, 1.09, 0, -.46), (-.188, .562, 1.008, 0, -.46),
              (-.03, .49, .88, 0, -.3), (.25, .462, .56, 0, -.062))
    shoe.form("seam", (.08, .482, .59, 0, -.04), (.29, .456, .55, 0, -.04))
    for z, y in [(-.012, -1.09), (.108, -.823)]:
        shoe.sweep("sheen", (-.34, y, z-.094, .061, .07), (0, y-.065, z+.046, .075, .068),
                   (.34, y, z-.094, .061, .07), across=(0, 0, 1))
    foot = shoe.joint(side+"sneaker", shin, (0, 0, -SHIN))
    return thigh, shin, foot


def build(root, weapon):
    palette_material()
    torso = body(root)
    limbs = []
    for s, side in [(-1, "Left "), (1, "Right ")]:
        limbs.append((*arm(torso[0], s, side, weapon), *leg(root, s, side)))
    return torso, limbs


def setup_studio(scene, head, size):
    """Match the game's three bands for F12 without changing the glTF material."""
    camera = bpy.data.cameras.new("Portrait")
    camera.type = "ORTHO"
    camera.ortho_scale = 20.25 * size
    lens = bpy.data.objects.new(camera.name, camera)
    scene.collection.objects.link(lens)
    target = Vector((0, 0, 8.5 * size))
    lens.location = target + Vector((-9, -38, 16))
    lens.rotation_euler = (target - lens.location).to_track_quat("-Z", "Y").to_euler()
    scene.camera = lens
    scene.render.engine = "CYCLES"
    scene.render.resolution_x = 720
    scene.render.resolution_y = 840
    scene.render.resolution_percentage = 100
    scene.render.filter_size = 1.1
    scene.cycles.samples = 8
    scene.cycles.use_denoising = False
    scene.view_settings.view_transform = "Standard"
    scene.world = bpy.data.worlds.new("Slate")
    scene.world.node_tree.nodes["Background"].inputs[0].default_value = (.174, .196, .236, 1)
    scene.render.dither_intensity = 0
    # Override only this view layer, keeping the real export material editable.
    paint = bpy.data.materials.new("Portrait • directional bands")
    scene.view_layers[0].material_override = paint
    tree = paint.node_tree
    tree.nodes.clear()

    def node(kind, x, y, *values, op=None):
        n = tree.nodes.new("ShaderNode"+kind)
        n.location = (x, y)
        if op:
            n.operation = op
        for port, value in zip(n.inputs, values):
            if isinstance(value, bpy.types.NodeSocket):
                tree.links.new(value, port)
            elif value is not None:
                port.default_value = value
        return n

    normal = node("NewGeometry", -1050, 0).outputs["Normal"]
    key = Vector((-4.6, -2.7, 8)).normalized()
    light = node("VectorMath", -840, 0, normal, key, op="DOT_PRODUCT").outputs["Value"]
    mid = node("Math", -635, 30, light, .3, op="GREATER_THAN")
    lit = node("Math", -635, -150, light, .72, op="GREATER_THAN")
    band = node("Math", -450, 0, mid.outputs[0], lit.outputs[0], op="ADD")
    row = node("Math", -270, 0, band.outputs[0], -1/3, 5/6, op="MULTIPLY_ADD")
    uv = node("TexCoord", -630, 400).outputs["UV"]
    col = node("SeparateXYZ", -430, 365, uv).outputs["X"]
    tex = node("CombineXYZ", -80, 320, col, row.outputs[0])
    atlas = node("TexImage", 120, 310, tex.outputs[0])
    atlas.image = bpy.data.materials["Rogue palette"].node_tree.nodes.active.image
    atlas.interpolation = "Closest"
    # Procedural eye on the mask, previewed in head-local space. The
    # in-game screen-space shader can also extend the wisp past the fringe.
    head.pass_index = 1
    obj = node("ObjectInfo", -420, -280).outputs["Object Index"]
    pos = node("TexCoord", -1110, -425).outputs["Object"]
    rel = node("VectorMath", -890, -445, pos, (.52, -1.32, 1.42), op="SUBTRACT")
    turn = node("VectorRotate", -680, -445, rel.outputs[0])
    turn.rotation_type = "Y_AXIS"
    turn.inputs["Angle"].default_value = .42
    slash = node("VectorMath", -465, -520, turn.outputs[0], (1.46, 1.3, 5.35), op="MULTIPLY")
    radius = node("VectorMath", -260, -520, slash.outputs[0], op="LENGTH").outputs["Value"]
    shape = node("Math", -55, -385, radius, 1., op="LESS_THAN")
    eye = node("Math", 145, -245, obj, shape.outputs[0], op="MULTIPLY")
    core = node("Math", -55, -620, radius, .64, op="LESS_THAN")
    ice = node("MixRGB", 145, -520, core.outputs[0], (.2, .74, 1., 1.), (.81, .98, 1., 1.))
    color = node("MixRGB", 445, 140, eye.outputs[0], atlas.outputs[0], ice.outputs[0])
    emit = node("Emission", 660, 140, color.outputs[0])
    node("OutputMaterial", 860, 140, emit.outputs[0])
    if not bpy.app.build_options.freestyle:
        return
    scene.render.use_freestyle = True
    style = scene.view_layers[0].freestyle_settings
    line = style.linesets[0] if style.linesets else style.linesets.new("Outline")
    line.select_crease = False
    line.select_border = False
    line.select_silhouette = True
    line.linestyle = bpy.data.linestyles.new("Ink")
    line.linestyle.color = (.003, .0035, .009)
    line.linestyle.thickness = 4

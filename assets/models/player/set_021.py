"""Set 02.1. Profiles use the upper-left study in thorn-and-ash.png.
Coordinates are relative to (60, 95) on that sheet, enlarged 1.5 times.
"""
from math import atan2, cos, sin, tau

import bmesh

# Palm and point landmarks. The original palm-to-tip line anchors the larger profile.
LANDMARKS = {-1: (151, 279, 619, 72), 1: (445, 287, 832, 23)}


def display_pose(obj, side):
    x, y, tip_x, tip_y = LANDMARKS[side]
    obj.rotation_mode = "ZYX"
    obj.rotation_euler = (0, atan2(-side*2.69, 7.7) - atan2(tip_x-x, tip_y-y), tau/2)
    obj.location = (side*4.25-3.40, 0, -1.6)


def weapon(mesh, side, held=False):
    blood = side < 0
    ox, oy, tx, ty = LANDMARKS[side]
    dx, dy = tx-ox, ty-oy

    def point(pair, height):
        x, y = pair[0]-ox, pair[1]-oy
        along = (x*dx+y*dy)/(dx*dx+dy*dy)
        across = (y*dx-x*dy)/(dx*dx+dy*dy)
        # Grow the cutting profile past the guard, keeping the wrapped grip fixed.
        growth = min(1.0, max(0.0, (along-.21)/.15))
        along += .25*max(0.0,along-.21)
        across *= 1 + .30*growth
        if held:
            # Half-turn about the palm-to-tip axis, leaving the strike direction intact.
            across, height = -across, -height
        return (side*2.69*along+7.7*across, height, side*2.69*across-7.7*along)

    def vertex(pair, height):
        mesh.vertices.append(point(pair, height))
        return len(mesh.vertices)-1

    def panel(color, depth, contour, edge="Charcoal"):
        # Closed relief that reads on both faces through a wrist roll.
        a, b = [[vertex(p, h) for p in contour] for h in (-depth, depth)]
        mesh.face(a, color)
        mesh.face(b, color)
        for i in range(len(a)):
            mesh.face((a[i-1], a[i], b[i], b[i-1]), edge)

    # Each station spans spine, grind line, cutting edge. The opposing
    # bevels meet at a thin edge instead of a constant-thickness extrusion.
    if blood:
        rows = [
            ((221,195),(253,221),(285,251)),
            ((264,164),(304,225),(311,249)),
            ((320,139),(329,199),(329,216)),
            ((358,108),(374,164),(375,175)),
            ((371,84),(403,145),(407,161)),
            ((386,67),(419,138),(429,153)),
            ((399,62),(430,133),(436,166)),
            ((444,48),(466,106),(471,115)),
            ((479,38),(500,84),(507,94)),
            ((514,38),(531,73),(537,82)),
            ((557,45),(566,67),(572,75)),
            ((591,57),(596,68),(599,73)),
            ((619,71),(618,72),(617,73))]
    else:
        rows = [
            ((537,202),(565,249),(584,270)),
            ((581,192),(611,256),(614,278)),
            ((624,180),(645,228),(650,240)),
            ((665,160),(682,197),(685,219)),
            ((691,146),(708,190),(713,212)),
            ((709,137),(720,183),(714,239)),
            ((747,116),(746,159),(751,201)),
            ((781,90),(782,128),(779,168)),
            ((808,59),(809,91),(805,130)),
            ((831,23),(831,27),(832,31))]
    last = None
    for i,(spine, ridge, edge) in enumerate(rows):
        d = min(.24, .24*(len(rows)-i-.85)/3)
        ring = [vertex(spine,-d*.56),vertex(ridge,-d),vertex(edge,0),
                vertex(ridge,d),vertex(spine,d*.56)]
        if last is None:
            mesh.face(ring,"Charcoal")
        else:
            body, grind = ("Charcoal","Crimson") if blood else ("Slate","Ice")
            for j,color in enumerate([body,grind,grind,body,"Slate"]):
                k = (j+1)%5
                mesh.face((last[j],last[k],ring[k],ring[j]),color)
        last = ring
    mesh.face(last,"Slate")

    if blood:
        panel("Slate",.255,[(251,181),(245,151),(275,157),(286,148),(277,133),
            (306,137),(318,128),(308,112),(337,119),(365,96),(370,82),(354,72),
            (418,49),(452,44),(459,52),(458,38),(513,38),(558,46),(592,58),
            (611,69),(540,58),(483,60),(428,74),(399,85),(363,121),(310,154),(263,173)])
        panel("Ivory",.265,[(360,72),(417,51),(449,46),(458,55),(465,42),
            (521,41),(558,48),(600,64),(529,52),(463,59),(395,77)])
        panel("Crimson",.275,[(242,219),(269,184),(301,177),(375,129),(386,115),
            (411,110),(427,89),(450,85),(484,65),(458,94),(438,99),(422,121),
            (397,125),(309,190),(303,205),(285,207),(276,220)])
        panel("CrimsonEdge",.285,[(260,211),(275,193),(295,186),(377,134),
            (389,118),(415,114),(432,92),(462,85),(437,97),(420,119),
            (392,123),(382,138),(308,186),(299,198),(286,198),(276,211)])
        panel("Slate",.26,[(283,220),(310,217),(335,191),(377,161),
             (423,138),(428,131),(401,138),(356,160),(316,188)])
        guard=[(216,139),(215,176),(225,199),(256,213),(289,222),(310,248),
               (281,239),(266,246),(274,264),(304,287),(252,284),(234,261),
               (204,249),(201,212),(191,196),(201,160)]
        cx,cy=229,229
    else:
        panel("Ice",.255,[(540,199),(559,204),(581,194),(579,173),(603,185),
            (618,180),(612,160),(635,171),(650,165),(643,147),(666,155),
            (679,149),(678,137),(710,132),(744,113),(784,82),(815,48),
            (832,23),(824,73),(801,131),(780,163),(785,105),(747,133),
            (678,175),(621,195),(579,199),(545,221)])
        panel("Ivory",.27,[(579,190),(643,168),(711,136),(749,112),
             (794,74),(829,30),(799,88),(747,126),(666,170),(604,193)])
        panel("Charcoal",.265,[(551,220),(608,207),(663,185),(728,155),
             (781,110),(750,155),(692,195),(641,217),(609,244),(566,253)])
        panel("Slate",.28,[(570,229),(623,206),(719,166),(631,213),(598,236)])
        panel("Ivory",.29,[(608,252),(640,222),(693,194),(716,189),
             (717,201),(689,206),(642,229),(614,262)])
        guard=[(546,157),(540,199),(550,221),(583,234),(610,246),(614,276),
               (598,264),(575,269),(573,290),(599,317),(550,303),(538,280),
               (514,263),(519,224),(513,205)]
        cx,cy=543,247
    panel("Charcoal" if blood else "Slate",.33,guard)
    panel("Slate" if blood else "Ice",.36,[
        (cx-15,cy-68),(cx-13,cy-37),(cx-4,cy-22),(cx+29,cy-10),
        (cx+19,cy+18),(cx+36,cy+42),(cx+6,cy+23),(cx-22,cy+15),(cx-24,cy-33)])
    for radius,depth,color in [(21,.39,"Charcoal"),(14,.43,"Crimson" if blood else "Ivory"),
                               (8,.46,"CrimsonEdge" if blood else "Ice")]:
        panel(color,depth,[(cx+radius*x,cy+radius*y) for x,y in
                           [(-.72,-1),(1,-.72),(.72,1),(-1,.72)]])

    # Curved grip, diagonal overlapping binding and a pointed ferrule.
    def grip(t,r,skew=0):
        result=[]
        for i in range(10):
            a=tau*i/10
            u=t+skew*cos(a)
            x=ox+59*u+7*u*u
            y=oy-44*u+10*u*u
            result.append(point((x+30*r*cos(a),y+46*r*cos(a)),r*sin(a)))
        return result

    wrap="Charcoal" if blood else "Ivory"
    mesh.loft([grip(-1.12,.32),grip(0,.32),grip(1.05,.32)],"Slate")
    for i in range(6):
        t=-1.05+i*.32
        mesh.loft([grip(t,.33,.13),grip(t+.07,.40,.13),grip(t+.30,.36,.13)],wrap)
    mesh.loft([grip(-1.34,.33),grip(-1.24,.46),grip(-1.04,.42)],"Slate" if blood else "Ice")
    mesh.loft([grip(-1.73,.02),grip(-1.31,.31)],"Slate" if blood else "Ivory")


def finish(obj):
    # Reorient each closed component after mirroring. Keep the bevels flat.
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    for f in bm.faces:
        f.smooth = False
    assert all(e.is_manifold for e in bm.edges)
    bm.to_mesh(obj.data)
    bm.free()
    obj.data.update()

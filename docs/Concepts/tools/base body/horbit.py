"""horbit.py fit.json out.png : every pose from the drawing's camera, then from its own front, side, back and top, standing on a real floor. Prints what is physically wrong"""
from hfit import *
MASS = dict(pelvis=.142, spine=.07, spine2=.069, chest=.11, chest2=.106, neck=.01, neck2=.01, head=.061); MASS.update({f'{b}.{s}': m for s in 'LR' for b, m in dict(upper=.014, upper2=.014, fore=.008, fore2=.008, hand=.006, thigh=.05, thigh2=.05, shin=.0465, foot=.0145).items()})
CH = {f'{a}.{s}': f'{b}.{s}' for s in 'LR' for a, b in dict(upper='upper2', upper2='fore', fore='fore2', fore2='hand', thigh='thigh2', thigh2='shin', shin='foot', foot='toe').items()}; CH.update(pelvis='spine', spine='spine2', spine2='chest', chest='chest2', chest2='neck', neck='neck2', neck2='head')
def com(pos, G): return sum(m*((pos[B[b]]+pos[B[CH[b]]])/2 if b in CH else pos[B[b]]+G[B[b]]@np.array([0, -.02, .09 if b == 'head' else 0])) for b, m in MASS.items())/sum(MASS.values())
FT = {s: np.flatnonzero(WT[:, [B['foot.'+s], B['toe.'+s]]].sum(1) > .6) for s in 'LR'}
def sole(P, s): f = P[FT[s]]; return f
def facts(q, v, j):
    P, pos, G = skin(v, j, q); z0 = P[:, 2].min(); L, R = [P[FT[s]] for s in 'LR']; c = com(pos, G); near = [f[f[:, 2] < z0+.03][:, :2] for f in (L, R)]; sup = np.vstack([n for n in near if len(n)]); hull = cv2.convexHull(sup.astype(np.float32)); d = -cv2.pointPolygonTest(hull, tuple(map(float, c[:2])), True)
    return P, pos, G, dict(com_outside_cm=round(d*100, 1), foot_gap_cm=(round((L[:, 2].min()-z0)*100, 1), round((R[:, 2].min()-z0)*100, 1)), sole_tilt=[round(float(np.degrees(np.arccos(np.clip((G[B['foot.'+s]]@Z)[2], -1, 1))))) for s in 'LR'])
def one(a):
    n, s, q, x = a; v, j = build(s); P, pos, G, f = facts(q, v, j); tint = shorts(v, j); d = cv2.imread(f'../targets/{n}.png'); im = shade(view(P, q, pos[0]), 1152, 1024, x[:3]*4, x[3], tint=tint)[0]; ims = [cv2.resize(cv2.addWeighted(d, .35, im, .65, 0), (560, 498), interpolation=cv2.INTER_AREA)[:, 40:520]]
    h = G[0]@-Y; fwd = np.degrees(np.arctan2(h[0], -h[1])); mid = np.array([pos[:, 0].mean(), pos[:, 1].mean(), P[:, 2].min()])
    for yaw, pit in ((0, 0), (90, 0), (180, 0), (0, 88)):
        r = q.copy(); r[0] = yaw-fwd; r[1] = pit; r[2] = 0; C = view(P, r, mid); im = shade(C, 480, 498, (225, 240, 455 if pit < 50 else 250), tint=tint)[0]
        if pit < 50: cv2.line(im, (10, 456), (470, 456), (60, 60, 200), 2)
        ims.append(im)
    row = np.hstack(ims).copy(); cv2.putText(row, f"{n}  weight {f['com_outside_cm']} cm outside feet, feet up L {f['foot_gap_cm'][0]} R {f['foot_gap_cm'][1]} cm, cam pitch {q[1]:.0f} roll {q[2]:.0f}", (10, 24), cv2.FONT_HERSHEY_SIMPLEX, .62, (0, 0, 180), 2, cv2.LINE_AA); return row, n, f
if __name__ == '__main__':
    s, qs, xs = load(sys.argv[1])
    with Pool(6) as p: R = p.map(one, [(n, s, qs[n], xs[n]) for n in NAMES])
    for r in R: print(r[1], r[2], 'pitch', round(qs[r[1]][1]), 'roll', round(qs[r[1]][2]))
    cv2.imwrite(sys.argv[2], np.vstack([r[0] for r in R[:3]])); cv2.imwrite(sys.argv[2].replace('.png', ' b.png'), np.vstack([r[0] for r in R[3:]]))

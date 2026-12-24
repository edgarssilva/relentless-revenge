"""htired.py : try worn out standing poses, quick clay view"""
from hfit import *
def pose(**k): q = Q0*0; [q.__setitem__(PI[a], v) for a, v in k.items()]; return q
def both(**k): return {a+s: v for a, v in k.items() for s in 'LR'}
TIRED = pose(yaw=35, pitch=20, lean=12, tilt=2, turn=-4, spf=10, chf=20, chs=2, nkf=16, hdf=10, hds=4, hdt=-4, **both(clu=-6, clf=8, fot=25, hab=4, grip=70), upsL=-20, upsR=-18, upfL=16, upfR=8, elbL=22, elbR=16, uptL=5, uptR=5, thfL=44, thsL=7, thtL=12, kneL=52, anfL=22, ansL=8, thfR=22, thsR=9, thtR=16, kneR=42, anfR=30, ansR=10)
def floor(q, j):   # turn each ankle so the sole lies flat
    for _ in range(12):
        G, pos = pose_mats(q, j)
        for s in 'LR':
            f = G[B['foot.'+s]]; g = G[B['shin.'+s]]; a = np.degrees(np.arctan2((f@-Y)[2], np.hypot(*(f@-Y)[:2]))); q[PI['anf'+s]] -= .8*a; x = f@X; b = np.degrees(np.arcsin(np.clip(x[2], -1, 1))); q[PI['ans'+s]] += (.6*b if s == 'L' else -.6*b)
    return q
if __name__ == '__main__':
    s, _, _ = load(sys.argv[1]); v, j = build(s); q = floor(TIRED.copy(), j); G, pos = pose_mats(q, j); print({k: round(q[PI[k]]) for k in ('anfL', 'ansL', 'anfR', 'ansR')}, 'feet up', (G[B['foot.L']]@Z).round(2), (G[B['foot.R']]@Z).round(2)); r = []
    for y in (35, 0, -90, 180): q[0] = y; P, pos, G = skin(v, j, q); r.append(shade(view(P, q, pos[0]), 520, 700, (360, 260, 380), tint=shorts(v, j))[0])
    zz = [P[np.isin(PART, i), 2].min() for i in ()] if 0 else [P[WT[:, [B[f'foot.{s}'], B[f'toe.{s}']]].sum(1) > .5, 2].min().round(3) for s in 'LR']; print('sole heights', zz); cv2.imwrite('view.png', np.hstack(r))

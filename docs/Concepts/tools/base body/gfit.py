"""Grounded poses: feet planted on a level floor first, legs solved from them, a level camera, weight over the feet, joints in a natural range. Then match the drawing.
gfit.py pose in out starts iters   |   gfit.py body in out iters   (ONLY=pose,pose)"""
from hfit import *
from horbit import com
SGN = dict(L=1, R=-1); LEG = ['fx', 'fy', 'fo', 'he', 'ks']   # ball of the foot on the floor (sideways, forward), toes out, heel lift, knee swivel
_drop = {'roll', 'turn'}|{k+s for s in 'LR' for k in ('thf', 'ths', 'tht', 'kne', 'anf', 'ans', 'ant', 'toe')}
UQ = [k for k in PN if k not in _drop]; UN = UQ+['ph']+[k+s for s in 'LR' for k in LEG]+['X0', 'X1', 'X2', 'X3']; UI = {k: i for i, k in enumerate(UN)}; NQ = len(UQ); QIX = np.array([PI[k] for k in UQ])
LIM = dict(pitch=(12, 36), lean=(0, 65), tilt=(-14, 14), spf=(-4, 34), sps=(-14, 14), spt=(-18, 18), chf=(0, 38), chs=(-12, 12), cht=(-18, 18), nkf=(-15, 40), nks=(-14, 14), nkt=(-28, 28), hdf=(-14, 35), hds=(-12, 12), hdt=(-34, 34), ph=(.45, .98)); [LIM.update({'fx'+s: (-.15, .75), 'fy'+s: (-.95, .85), 'fo'+s: (3, 60), 'he'+s: (0, 58), 'ks'+s: (-9, 9), 'upt'+s: (-65, 65), 'fot'+s: (-65, 65), 'elb'+s: (6, 135)}) for s in 'LR']
ULO, UHI = [np.array([LIM[k][i] if k in LIM else QLO[PI[k]]*(i == 0)+QHI[PI[k]]*(i == 1) if k in PI else (XLO, XHI)[i][int(k[1])] for k in UN], float) for i in (0, 1)]
# how each foot meets the floor: heel lift range. and how far the weight may leave the feet (metres, minus = must be inside by that much)
FEET = {'front hit1': dict(L=(0, 12), R=(0, 6)), 'front hit3': dict(L=(20, 58), R=(0, 6)), 'back run1': dict(L=(15, 58), R=(0, 6)), 'back hit3': dict(L=(0, 6), R=(15, 58)), 'back ready': dict(L=(20, 58), R=(0, 6)), 'front idle': dict(L=(0, 10), R=(0, 6))}
OUT = {'front hit1': -.03, 'front hit3': -.01, 'back run1': .10, 'back hit3': -.01, 'back ready': .0, 'front idle': -.04}
STEP = {'back run1': .86, 'back ready': .8, 'back hit3': .7, 'front hit3': .7}
WIDE = {'back ready': .25, 'back run1': .14, 'back hit3': .24, 'front hit3': .24, 'front idle': .38}
def act(n, u, q, pos, G):
    f = lambda b: pos[0][1]-pos[B[b]][1]; o = lambda S: (pos[B['hand.'+S]][0]-pos[0][0])*(1 if S == 'L' else -1); a = lambda k: q[PI[k]]; lo = lambda x, m, sc: max(0, m-x)/sc; hi = lambda x, m, sc: max(0, x-m)/sc; L = [lo(u[UI['fxL']]+u[UI['fxR']], WIDE.get(n, 0), .06)]
    roll = np.degrees(np.arcsin(np.clip((G[7]@X)[2], -1, 1))); face = np.degrees(np.arcsin(np.clip((G[7]@-Y)[2], -1, 1))); L += [hi(abs(roll), 13, 8), lo(face, -52, 10)]
    sh = lambda S: abs(pos[B['fore.'+S]][0]-pos[B['upper.'+S]][0]); shin = lambda S: f('shin.'+S)-f('foot.'+S); chest = np.degrees(np.arccos(np.clip((G[4]@Z)[2], -1, 1))); neck = abs(a('nkt')+a('hdt'))
    Fw = G[4]@-Y
    for S, g in SGN.items():
        ax = unit(pos[B['fore.'+S]]-pos[B['upper2.'+S]]); fd = unit(pos[B['hand.'+S]]-pos[B['fore.'+S]]); p = fd-ax*(fd@ax); L.append(lo(p@Fw, .35*np.linalg.norm(p), .11))
    if n == 'front hit1': L += [lo(u[UI['fyR']]-u[UI['fyL']], .22, .08), hi(f('hand.L'), .10, .1), hi(f('fore.L'), -.02, .08), hi(sh('L'), .17, .06), lo(a('elbL'), 22, 10), lo(-(u[UI['fyL']]+u[UI['fyR']])/2, -.02, .06), lo(a('kneR'), 60, 8), lo(a('kneL'), 42, 8), hi(face, -20, 8)]
    kn = lambda S: (pos[B['shin.'+S]][0]-pos[B['foot.'+S]][0])*(1 if S == 'L' else -1)
    if n == 'front hit3': L += [lo(kn('R'), .0, .03), lo(shin('R'), .0, .05), hi(f('hand.L'), .32, .1), hi(f('hand.R'), .38, .1), lo(a('kneR'), 55, 9), lo(a('elbL'), 20, 10), hi(u[UI['foL']], 18, 8), hi(face, -14, 8)]
    if n == 'back run1': L += [lo(a('kneR'), 34, 9), lo(a('kneL'), 42, 9), lo(u[UI['heL']], 38, 9), hi(u[UI['foL']], 10, 8), hi(u[UI['fxL']], .16, .05), hi(f('fore.R'), -.04, .08), lo(f('hand.R'), .0, .08), hi(o('R'), .40, .08), lo(a('elbR'), 45, 10), hi(pos[B['hand.R']][2]-pos[B['fore.R']][2], .0, .05)]
    if n == 'back hit3': L += [lo(kn('L'), .0, .03), hi(a('elbR'), 20, 8), hi(f('hand.R'), -.12, .1), hi(u[UI['foL']], 10, 6), lo(chest, 52, 7), hi(neck, 34, 8), lo(shin('L'), .04, .05)]
    if n == 'back ready': L += [lo(u[UI['heL']], 50, 8), hi(u[UI['fxL']], .18, .05), lo(shin('R'), .10, .05), hi(f('hand.R'), -.02, .1), hi(o('R'), .46, .08), lo(a('elbR'), 45, 10), lo(face, -40, 10), hi(face, -22, 6), hi(abs(a('tilt')), 5, 4), hi(u[UI['foL']], 14, 8)]
    if n == 'front idle': L += [lo(a('kneL'), 26, 8), hi(a('kneL'), 50, 8), lo(a('kneR'), 44, 9), hi(f('hand.L'), 0.23, .05), lo(a('spf')+a('chf'), 46, 8), lo(f('hand.R'), .12, .08), lo(o('R'), .30, .05), hi(o('L'), .42, .08), hi(abs(roll), 8, 6), hi(face, -40, 6), hi(u[UI['foL']], 28, 8)]
    return .22*sum(min(x, 4)**2 for x in L)
def stride(n, u): return 6*max(0, STEP.get(n, 0)-abs(u[UI['fyL']]-u[UI['fyR']]))
NAT = {}; [NAT.update({'thf'+s: (-18, 118), 'ths'+s: (-10, 48), 'tht'+s: (-28, 45), 'kne'+s: (6, 138), 'anf'+s: (-48, 32), 'ans'+s: (-15, 15), 'ant'+s: (-15, 15)}) for s in 'LR']; NIX = np.array([PI[k] for k in NAT]); NLO, NHI = np.array(list(NAT.values()), float).T
def euler(R): b = np.arcsin(np.clip(R[0, 2], -1, 1)); return np.degrees(np.arctan2(-R[1, 2], R[2, 2])), np.degrees(b), np.degrees(np.arctan2(-R[0, 1], R[0, 0]))
def frame(v, p): v = unit(v); p = unit(p-v*(p@v)); return np.stack([v, p, np.cross(v, p)], 1)
def ground(u, j):
    """u -> joint angles with both feet where they were put; also how far a leg would have to stretch (m)"""
    q = np.zeros(len(PN)); q[QIX] = u[:NQ]; R0 = rot(1, np.radians(q[PI['tilt']]))@rot(0, np.radians(q[PI['lean']])); fl = j[0][2]-u[UI['ph']]; over = 0; tg = {}
    for s, g in SGN.items():
        fx, fy, fo, he, ks = u[UI['fx'+s]:UI['fx'+s]+5]; t, k, a, b = [B[f'{x}.{s}'] for x in ('thigh', 'shin', 'foot', 'toe')]; Rz = rot(2, np.radians(g*fo)); Gf = Rz@rot(0, np.radians(he)); ball = np.array([j[0][0]+g*fx, j[0][1]-fy, fl+j[b][2]]); ank = ball+Gf@(j[a]-j[b]); hip = j[0]+R0@(j[t]-j[0]); pole = rot(2, np.radians(g*(fo+ks)))@-Y; e1, e2 = j[k]-j[t], j[a]-j[k]; goal = ank.copy(); tg[s] = (ball, Rz)
        for it in range(3):
            d = goal-hip; L = np.linalg.norm(d); C = e1[1]*e2[1]+e1[2]*e2[2]; S = e1[2]*e2[1]-e1[1]*e2[2]; m = np.hypot(C, S); w = (L*L-e1@e1-e2@e2)/2-e1[0]*e2[0]; x = np.clip(w/m, -1, np.cos(np.radians(5))); kn = np.arccos(x)+np.arctan2(S, C)
            if it == 0: over += max(0, w/m-np.cos(np.radians(5)))*3
            kn = max(kn, np.radians(3)); c = e1+rot(0, kn)@e2; Gt = frame(d, pole)@frame(c, -Y).T; a_, b_, c_ = euler(R0.T@Gt); q[PI['thf'+s]], q[PI['ths'+s]], q[PI['tht'+s]], q[PI['kne'+s]] = -a_, -g*b_, g*c_, np.degrees(kn)
            if it < 2:   # the twist is shared along the thigh, so nudge until the ankle is exactly there
                T1 = R0@rot(0, np.radians(a_))@rot(1, np.radians(b_))@rot(2, np.radians(c_)*.45); T2 = T1@rot(2, np.radians(c_)*.55); t2 = t+1; got = hip+T1@(j[t2]-j[t])+T2@(j[k]-j[t2])+T2@rot(0, kn)@e2; goal = goal+(ank-got)
        T2 = R0@rot(0, np.radians(a_))@rot(1, np.radians(b_))@rot(2, np.radians(c_)); a_, b_, c_ = euler((T2@rot(0, kn)).T@Gf); q[PI['anf'+s]], q[PI['ans'+s]], q[PI['ant'+s]], q[PI['toe'+s]] = -a_, g*b_, g*c_, he
    return q, over, tg, fl
def feet_pts(v, j):   # outline of each rest sole around its ball joint
    o = {}
    for s in 'LR':
        f = v[WT[:, [B['foot.'+s], B['toe.'+s]]].sum(1) > .6]; f = f[f[:, 2] < .025]-j[B['toe.'+s]]; y = f[:, 1]; bl = f[np.abs(y) < .02]; hl = f[y > y.max()-.04]; o[s] = (np.array([bl[bl[:, 0].argmin()], bl[bl[:, 0].argmax()], f[y.argmin()]])[:, :2], np.array([hl[hl[:, 0].argmin()], hl[hl[:, 0].argmax()]])[:, :2])
    return o
def outside(c, tg, fp, u):
    P = []
    for s in 'LR': ball, Rz = tg[s]; P += [ball[:2]+Rz[:2, :2]@p for p in fp[s][0]]+([ball[:2]+Rz[:2, :2]@p for p in fp[s][1]] if u[UI['he'+s]] < 12 else [])
    return -cv2.pointPolygonTest(cv2.convexHull(np.array(P, np.float32)), (float(c[0]), float(c[1])), True)
def segd(a0, a1, b0, b1):
    t = np.linspace(0, 1, 6)[:, None]; return np.linalg.norm((a0+(a1-a0)*t)[:, None]-(b0+(b1-b0)*t)[None], axis=2).min()
def clash(pos):
    p = lambda b: pos[B[b]]; t = 0
    for s in 'LR':
        for l in 'LR': t += max(0, .125-segd(p('fore2.'+s), p('finger3-1.'+s), p('thigh.'+l), p('shin.'+l)))+max(0, .10-segd(p('fore2.'+s), p('finger3-1.'+s), p('shin.'+l), p('foot.'+l)))
        t += max(0, .17-segd(p('fore.'+s), p('finger3-1.'+s), p('spine'), p('chest2')))
    return t+max(0, .11-segd(p('shin.L'), p('foot.L'), p('shin.R'), p('foot.R')))+max(0, .13-segd(p('thigh2.L'), p('shin.L'), p('thigh2.R'), p('shin.R')))
SOFT = {k: v for k, v in dict(tilt=6, sps=6, spt=8, chs=5, cht=8, nks=7, nkt=12, hds=6, hdt=16).items()}; SIX = np.array([PI[k] for k in SOFT]); SV = np.array(list(SOFT.values()), float)
def gloss(bd, fp, tg, n, u, full=False, kw=.22):
    v, j, vf = bd; q, over, ft, fl = ground(u, j); x = u[-4:]; t = loss((v, j, vf), tg, q, x, kw=kw); G, pos = pose_mats(q, j); c = com(pos, G); o = outside(c, ft, fp, u); bad = np.maximum(np.maximum(NLO-q[NIX], q[NIX]-NHI), 0)
    ph = 2*min(over, 2)+.6*min((max(0, o-OUT[n])/.05)**2, 9)+.5*np.sum(np.minimum(bad/10, 3)**2)+8*clash(pos)+.05*np.sum((q[SIX]/SV)**2)/3+.15*((u[UI['pitch']]-24)/8)**2+stride(n, u)+act(n, u, q, pos, G)
    return (t+ph, dict(image=t, phys=ph, out_cm=o*100, over=over, bad={k: round(b) for k, b in zip(NAT, bad) if b > 1}, clash=clash(pos), q=q)) if full else t+ph
def bounds(n):
    lo, hi = ULO.copy(), UHI.copy()
    for s in 'LR': lo[UI['he'+s]], hi[UI['he'+s]] = FEET[n][s]
    return lo, hi
def fromq(q, x, j):   # a start from an ungrounded pose: put its feet down
    G, pos = pose_mats(q, j); Rt = rot(2, -np.radians(q[PI['turn']])); u = np.zeros(len(UN)); u[:NQ] = q[QIX]; u[UI['yaw']] = q[0]+q[PI['turn']]; z = min(pos[B['toe.L']][2], pos[B['toe.R']][2]); u[UI['ph']] = j[0][2]-z+j[B['toe.L']][2]
    for s, g in SGN.items(): d = Rt@(pos[B['toe.'+s]]-pos[0]); f = Rt@G[B['foot.'+s]]@-Y; u[UI['fx'+s]] = g*d[0]; u[UI['fy'+s]] = -d[1]; u[UI['fo'+s]] = np.degrees(np.arctan2(g*f[0], -f[1])); u[UI['he'+s]] = 25
    u[-4:] = x; return u
def pjob(a):
    n, s, u0, seed, it = a; bd = body(s); v, j = build(s); fp = feet_pts(v, j); tg = tgt(n); lo, hi = bounds(n); r = np.random.default_rng(seed); u = u0.copy()
    if seed: u = u+r.normal(size=len(u))*(hi-lo)*.10; u[0] = u0[0]+r.uniform(-50, 50); u[UI['ph']] = r.uniform(.55, .9)
    lo[0], hi[0] = u[0]-35, u[0]+35; u = np.clip(u, lo, hi)
    b = cma(lambda w: gloss(bd, fp, tg, n, w, kw=.45), u, lo, hi, .22, it, 24, seed); b = cma(lambda w: gloss(bd, fp, tg, n, w), b[1], lo, hi, .10, it, 24, seed+1); return n, b[0], b[1]
KP_T = dict(head=1, neck=.8, pelvis=1.5, ls=1.2, rs=1.2, le=1.2, re=1.2, lw=1.2, rw=1.2, lk=1., rk=1., la=1.6, ra=1.6, lt=1.2, rt=1.2); KPW = np.array([KP_T[k] for k in KN])
def physical(n, u, q, over, ft, fp, G, pos):
    o = outside(com(pos, G), ft, fp, u); bad = np.maximum(np.maximum(NLO-q[NIX], q[NIX]-NHI), 0); return 2*min(over, 2)+.6*min((max(0, o-OUT[n])/.05)**2, 9)+.5*np.sum(np.minimum(bad/10, 3)**2)+8*clash(pos)+.05*np.sum((q[SIX]/SV)**2)/3+.15*((u[UI['pitch']]-24)/8)**2+stride(n, u)+act(n, u, q, pos, G)
def kloss(j, vf, fp, tg, n, u):   # joints and face only, no drawing of the body: fast, and pulls from far away
    q, over, ft, fl = ground(u, j); x = u[-4:]; G, pos = pose_mats(q, j); kp = pos[KI]+np.einsum('nij,nj->ni', G[KI], KO); e = np.hypot(*(project(kp, q, pos[0], x)[:, :2]-tg['kp']).T); dv = view(np.stack([G[7]@-Y, G[7]@Z]), q, np.zeros(3)); up = G[0]@Z; tw = view(np.eye(3), q, np.zeros(3))[:, 2]; h = tw-up*(tw@up); h /= np.linalg.norm(h)+1e-9; b = np.hypot(*(project((pos[0]+up*.07+h*.12)[None], q, pos[0], x)[0, :2]-tg['belt'].mean(0)))
    t = 2.2*np.mean(KPW*(np.sqrt(1+(e/6)**2)-1))+.25*min(b/6, 6)+tg['lw']*(.8*(1-dv[0]@tg['look'][0])+.4*(1-dv[1]@tg['look'][1]))+.35*np.mean(((q-Q0)/(QHI-QLO))[2:]**2)
    if tg['bh']: k_ = B['hand.'+tg['bh']]; n_ = unit(np.cross(j[k_+4]-j[k_], j[k_+13]-j[k_]))*(1 if tg['bh'] == 'L' else -1); t += .25*(1-(G[k_]@n_)@tw)
    if tg['behind']: h_, k_, g_ = tg['behind']; zz = view(np.stack([pos[B[h_]], pos[B[k_]]]), q, pos[0])[:, 2]; t += 1.5*np.clip(zz[0]-zz[1]+g_, 0, .4)
    return t+physical(n, u, q, over, ft, fp, G, pos), e.mean()*4
def kjob(a):
    n, s, u0, seed, it = a; v, j = build(s); fp = feet_pts(v, j); tg = tgt(n); lo, hi = bounds(n); r = np.random.default_rng(seed); u = u0.copy(); f = lambda w: kloss(j, None, fp, tg, n, w)[0]
    if seed: u = u+r.normal(size=len(u))*(hi-lo)*.12; u[0] = u0[0]+r.uniform(-45, 45); u[UI['ph']] = r.uniform(.55, .9)
    u[UI['X0']] = np.clip(u[UI['X0']], 150, 185); lo[0], hi[0] = u[0]-40, u[0]+40; u = np.clip(u, lo, hi); b = cma(f, u, lo, hi, .25, it, 20, seed); b = cma(f, b[1], lo, hi, .08, it, 20, seed+7); return n, b[0], b[1], kloss(j, None, fp, tg, n, b[1])[1]
UG = [('X0 X1 X2 ph fxL fyL fxR fyR lean tilt pitch'.split(), .06)]+[([k for k in UN if k[-1] == S and k[:-1] in ('fx', 'fy', 'fo', 'he', 'ks')], .15) for S in 'LR']+[([k for k in UN if k[-1] == S and k[:-1] in ('clu', 'clf', 'upf', 'ups', 'upt', 'elb', 'fot', 'hab', 'haf', 'grip')], .15) for S in 'LR']+[('nkf nks nkt hdf hds hdt'.split(), .15), ('lean tilt spf sps spt chf chs cht ph'.split(), .1), ('yaw pitch X0 X1 X2 X3 ph lean'.split(), .06)]
def gjob(a):   # the full look, one group of joints at a time
    n, s, u, seed, it = a; bd = body(s); v, j = build(s); fp = feet_pts(v, j); tg = tgt(n); lo, hi = bounds(n); lo[0], hi[0] = u[0]-25, u[0]+25; u = np.clip(u, lo, hi); b = gloss(bd, fp, tg, n, u)
    for k, (names, sg) in enumerate(UG):
        ii = [UI[x] for x in names]
        def f(w): y = u.copy(); y[ii] = w; return gloss(bd, fp, tg, n, y)
        c = cma(f, u[ii], lo[ii], hi[ii], sg*(1, 1.6, .6)[seed % 3], it, 14, seed*31+k)
        if c[0] < b: b = c[0]; u = u.copy(); u[ii] = c[1]
    return n, b, u
def polish(a): n, s, u, seed, it, sg = a; bd = body(s); v, j = build(s); fp = feet_pts(v, j); tg = tgt(n); lo, hi = bounds(n); lo[0], hi[0] = u[0]-20, u[0]+20; f = lambda w: gloss(bd, fp, tg, n, w); u = np.clip(u, lo, hi); b0 = f(u); b = cma(f, u, lo, hi, sg, it, 24, seed); return (n, b[0], b[1]) if b[0] < b0 else (n, b0, u)
def gshape(a): s, us = a; bd = body(s); v, j = build(s); fp = feet_pts(v, j); return np.mean([gloss(bd, fp, tgt(n), n, us[n]) for n in NAMES])+prior(s)
def loadu(path):
    d = json.load(open(path)); s, qs, xs = load(path); v, j = build(s); return s, {n: np.array([d['u'][n][k] for k in UN]) if 'u' in d else fromq(qs[n], xs[n], j) for n in NAMES}
def saveu(path, s, us):
    v, j = build(s); qs = {n: ground(us[n], j)[0] for n in NAMES}; xs = {n: us[n][-4:] for n in NAMES}; save(path, s, qs, xs); d = json.load(open(path)); d['u'] = {n: dict(zip(UN, map(float, us[n]))) for n in NAMES}; json.dump(d, open(path, 'w'), indent=0)
def tell(s, us):
    bd = body(s); v, j = build(s); fp = feet_pts(v, j); T = []
    for n in NAMES: t, i = gloss(bd, fp, tgt(n), n, us[n], True); T.append(t); print(f"{n:11s} {t:.2f} image {i['image']:.2f} physical {i['phys']:.2f} weight outside {i['out_cm']:.0f} cm, stretch {i['over']:.2f}, clash {i['clash']*100:.1f} cm, beyond natural {i['bad']} yaw {us[n][0]:.0f} pitch {us[n][UI['pitch']]:.0f}")
    print('mean', round(np.mean(T), 3))
if __name__ == '__main__':
    ONLY = os.environ['ONLY'].split(',') if 'ONLY' in os.environ else NAMES; c = sys.argv[1]; t0 = time.time(); s, us = loadu(sys.argv[2]); N = int(os.environ.get('POOL', 20))
    if c == 'pose':
        st, it = int(sys.argv[4]), int(sys.argv[5])
        with Pool(N) as p: R = p.map(pjob, [(n, s, us[n], k, it) for k in range(st) for n in ONLY], chunksize=1)
        alt = {}
        for n in ONLY: r = sorted([r for r in R if r[0] == n], key=lambda r: r[1]); us[n] = r[0][2]; alt[n] = [(round(x[1], 2), x[2].tolist()) for x in r[:6]]; print(n, [(round(x[1], 2), round(x[2][0])) for x in r[:6]])
        json.dump(alt, open(sys.argv[3].replace('.json', '.alt.json'), 'w'))
    if c == 'joints':   # joints in out starts iters
        with Pool(N) as p: R = p.map(kjob, [(n, s, us[n], k, int(sys.argv[5])) for k in range(int(sys.argv[4])) for n in ONLY], chunksize=1)
        alt = {}
        for n in ONLY: r = sorted([r for r in R if r[0] == n], key=lambda r: r[1]); us[n] = r[0][2]; alt[n] = [x[2].tolist() for x in r[:5]]; print(n, [(round(x[1], 2), f'{x[3]:.0f}px', round(x[2][0])) for x in r[:6]])
        json.dump(alt, open(sys.argv[3].replace('.json', '.alt.json'), 'w'))
    if c == 'groups':   # groups in out variants iters   (starts from the .alt.json list when there is one)
        ap = sys.argv[2].replace('.json', '.alt.json'); alt = json.load(open(ap)) if os.path.exists(ap) and 'NOALT' not in os.environ else {}
        with Pool(N) as p: R = p.map(gjob, [(n, s, np.array(w), k, int(sys.argv[5])) for k in range(int(sys.argv[4])) for n in ONLY for w in (alt.get(n) or [us[n]])[:4]], chunksize=1)
        for n in ONLY: r = sorted([r for r in R if r[0] == n], key=lambda r: r[1]); us[n] = r[0][2]; print(n, [(round(x[1], 2), round(x[2][0])) for x in r[:5]])
    if c == 'polish':
        with Pool(N) as p: R = p.map(polish, [(n, s, us[n], k, int(sys.argv[4]), (.03, .06, .1)[k % 3]) for k in range(3) for n in ONLY], chunksize=1)
        for n in ONLY: us[n] = min([r for r in R if r[0] == n], key=lambda r: r[1])[2]
    if c == 'body':
        with Pool(N) as p: ev = lambda vs: p.map(gshape, [(w, us) for w in vs], chunksize=1); b = cma(lambda w: ev([w])[0], s, SLO, SHI, .08, int(sys.argv[4]), 40, 1, many=ev); s = b[1]
    saveu(sys.argv[3], s, us); tell(s, us); print(round(time.time()-t0), 's')

"""Hill climb of the human body: bare arms match the drawn arms, the rest sits inside the drawn clothes, joints sit where they are drawn."""
from human import *; import json, time
from multiprocessing import Pool
from scipy.ndimage import distance_transform_edt as edt
import fit as F0, targets as TG
from fit import cma, BELT, GAP
NAMES = TG.NAMES; W, H = 288, 256; cv2.setNumThreads(1); XLO, XHI = np.array([90., 60, 40, .0]), np.array([190., 230, 220, .12])
# ---- light copy of the mesh for scoring: real points only, so sliders and weights still apply
VR, JR = build(S0); own = WT.argmax(1); hd = own == B['head']; fing = np.array([BONES[i].startswith('finger') for i in own]); cell = np.where(hd, .034, np.where(fing, .013, .024)); key = np.concatenate([np.floor(VR/cell[:, None]).astype(int), hd[:, None]*1, fing[:, None]*2], 1); _, inv = np.unique(key, axis=0, return_inverse=True); inv = inv.ravel(); nc = inv.max()+1
cen = np.stack([np.bincount(inv, VR[:, i], nc)/np.bincount(inv, minlength=nc) for i in range(3)], 1); dd = np.linalg.norm(VR-cen[inv], axis=1); od = np.lexsort((dd, inv)); rep = od[np.unique(inv[od], return_index=True)[1]]
Tq = np.vstack([F[:, [0, 1, 2]], F[:, [0, 2, 3]]]); Tl = inv[Tq]; Tl = Tl[(Tl[:, 0] != Tl[:, 1]) & (Tl[:, 1] != Tl[:, 2]) & (Tl[:, 0] != Tl[:, 2])].astype(np.int32); Tl = Tl[np.unique(np.sort(Tl, 1), axis=0, return_index=True)[1]]; WL = WT[rep]
# ---- which part of him each point is: 1 head 2 torso with sleeves 3 left arm 4 right arm 5 left leg 6 right leg 7 left shank and foot 8 right 9 hips
def partof(v, j, own):
    p = np.full(len(v), 2); n = [BONES[i] for i in own]; p[[x in ('head',) for x in n]] = 1; p[[x == 'pelvis' for x in n]] = 9
    for s, S in ((0, 'L'), (1, 'R')):
        a, e = j[B['upper.'+S]], j[B['fore.'+S]]; t = (v-a)@(e-a)/((e-a)@(e-a)); k, m = j[B['shin.'+S]], j[B['foot.'+S]]; u = (v-k)@(m-k)/((m-k)@(m-k))
        p[np.array([x[-1] == S and x.split('.')[0].rstrip('0123456789-') in ('upper', 'fore', 'hand', 'finger') for x in n]) & (t > .43)] = 3+s
        p[[x in ('thigh.'+S, 'thigh2.'+S, 'knee.'+S) for x in n]] = 5+s; q = np.array([x == 'shin.'+S for x in n]); p[q & (u < .55)] = 5+s; p[q & (u >= .55)] = 7+s; p[[x in ('foot.'+S, 'toe.'+S) for x in n]] = 7+s
    return p
PT = partof(VR, JR, own)[rep]; PT_T = np.array([np.bincount(PT[t]).argmax() for t in Tl]).astype(np.int16)
def body(s): v, j = build(s); return v[rep], j, v[FACE]
OK = {1: (1, 2), 2: (1, 3, 20), 3: (4,), 4: (5,), 5: (61,), 6: (62,), 7: (7, 61), 8: (8, 62), 9: (61, 62, 3, 20)}   # where a part may show
MARG = {1: 2.2, 2: .7, 3: 0, 4: 0, 5: 1.6, 6: 1.6, 7: 1., 8: 1., 9: 1.4}   # cloth thickness and air, in quarter pixels (8 mm each)
KJ = dict(head=(('head', (0, -.03, .09))), neck=('neck', 0), pelvis=('pelvis', 0), ls=('upper.L', 0), rs=('upper.R', 0), le=('fore.L', 0), re=('fore.R', 0), lw=('hand.L', 0), rw=('hand.R', 0), lk=('shin.L', 0), rk=('shin.R', 0), la=('foot.L', 0), ra=('foot.R', 0), lt=('toe.L', (0, -.05, 0)), rt=('toe.R', (0, -.05, 0)))
KW = dict(head=.5, neck=.2, pelvis=.15, ls=.25, rs=.25, le=1.6, re=1.6, lw=1.8, rw=1.8, lk=2., rk=2., la=2.4, ra=2.4, lt=2.2, rt=2.2); KN = list(KJ); KWA = np.array([KW[k] for k in KN]); KWA = KWA/KWA.mean(); KI = np.array([B[KJ[k][0]] for k in KN]); KO = np.array([KJ[k][1] if KJ[k][1] else (0, 0, 0) for k in KN], float)
def target(n):
    a = TG.labels(n).astype(int); g = TG.legs(n); a = np.where(a == 6, 60+g, a); bg = edt(a != 0); D_ = np.stack([np.zeros((H, W))]+[np.minimum(np.where(np.isin(a, OK[p]), np.maximum(MARG[p]-bg, 0), edt(~np.isin(a, OK[p]))+MARG[p]*(a == 0)), 12)/9 for p in range(1, 10)]).astype(np.float32); D_[:, a == 255] = 0
    cov = a.copy()   # clothes have thickness: boots about 1.2 cm, the shirt a little
    for l_, e_ in ((7, 2), (8, 2), (3, 1)): cov[(a == l_) & (edt(a == l_) <= e_)] = 0
    cov[(a == 20) & (edt(np.isin(a, (1, 2, 3, 20))) <= 3.5)] = 0
    gp = np.zeros((1024, 1152), np.uint8); cv2.fillPoly(gp, [np.array(GAP[n], np.int32)], 1); gap = (gp[2::4, 2::4] > 0) & (a == 0); return dict(a=a.astype(np.int16), cov=cov.astype(np.int16), D=D_, kp=np.array([TG.K[n][k] for k in KN])/4., gap=gap, area=np.maximum(np.bincount(a.ravel(), minlength=256), 1), belt=np.array(BELT[n])/4., behind=BEHIND.get(n), kw=KWA*np.array([KX.get(n, {}).get(k, 1.) for k in KN]), bw=.45 if n == 'back ready' else .22, bh=BACKHAND.get(n), belts=n != 'front idle', lw=.5 if n[:4] == 'back' else 1.7 if n == 'front hit3' else 1., flat=FLAT[n], face=np.array(FACE_AT[n])/4., look=LOOK[n])
# face marks on the mesh, and where the hood opening puts them on the page: forehead at the brow, chin at the jaw
_h = np.flatnonzero((own == B['head']) & (np.abs(VR[:, 0]) < .012)); _z0, _z1 = VR[_h, 2].min(), VR[_h, 2].max(); _pick = lambda a, b: _h[np.where((VR[_h, 2] > _z0+(_z1-_z0)*a) & (VR[_h, 2] < _z0+(_z1-_z0)*b), VR[_h, 1], 9).argmin()]; FACE = [_pick(.72, .86), _pick(.04, .14)]
FACE_AT = {'front hit1': ((492,128),(588,268)), 'front hit3': ((425,215),(520,352)), 'back run1': ((228,96),(258,215)), 'back hit3': ((376,108),(392,232)), 'back ready': ((296,72),(278,185)), 'front idle': ((212,150),(330,300))}
DOWN = 32; FLAT = {'front hit1': (('foot.R', 1), ('foot.L', .4)), 'front hit3': (('foot.R', 1),), 'back run1': (('foot.R', 1),), 'back hit3': (('foot.L', 1),), 'back ready': (('foot.R', 1),), 'front idle': (('foot.R', 1), ('foot.L', .4))}; KX = {'back ready': dict(rk=2.6, lk=2.2, la=5, lt=3), 'back hit3': dict(rk=1.6, ra=1.4)}; BACKHAND = {'back run1': 'L'}; BEHIND = {'front idle': ('hand.R', 'shin.R', .10)}; LOOK = {}   # which way the face points: square to the edge of the hood opening, a little towards or away from us
for n_, a_ in (('front hit1', 22), ('front hit3', 28), ('back run1', -8), ('back hit3', -14), ('back ready', -22), ('front idle', 20)):
    d_ = np.array(F0.SPOT[n_][4], float)-F0.SPOT[n_][0]; l_ = np.linalg.norm(d_); d_ /= l_; p_ = np.array([-d_[1], d_[0]]); p_ = p_ if p_[0] < 0 else -p_; g_ = np.radians(-DOWN); rr_ = np.array([[np.cos(g_), -np.sin(g_)], [np.sin(g_), np.cos(g_)]]); p_, d_ = rr_@p_, rr_@d_; c_, s_ = np.cos(np.radians(a_)), np.sin(np.radians(a_)); LOOK[n_] = (np.array([p_[0]*c_, p_[1]*c_, s_]), np.array([-d_[0], -d_[1], 0]))
WIN = np.array([0, 10., 2.6, 1.5, 1.5, 1.8, 1.8, 1.4, 1.4, 6.0]); REF = {1: (1, 2), 2: (3, 20), 3: (4,), 4: (5,), 5: (61,), 6: (62,), 7: (7,), 8: (8,), 9: (3,)}
def project(P, q, org, x): c = view(P, q, org); f = 1/(1-c[:, 2:3]*x[3]); return np.concatenate([c[:, :2]*f*x[0]+x[1:3], c[:, 2:3]], 1)
def loss(bd, tg, q, x, full=False, kw=.15):
    v, j, vf = bd; P, pos, G = skin(v, j, q, WL); fp = np.stack([(WT[i, :, None, None]*G).sum(0)@(vf[k])+(WT[i][:, None]*(pos-np.einsum('bij,bj->bi', G, j))).sum(0) for k, i in enumerate(FACE)]); S = project(P, q, pos[0], x).astype(np.float32); ix, _ = F0.raster_fast(S, Tl, W, H); r = np.where(ix >= 0, PT_T[np.maximum(ix, 0)], 0); a = tg['a']; ar = tg['area']; t = 0; info = {}
    for p in range(1, 10):   # stay inside your own clothes
        m = r == p; ref = min(max(sum(ar[l] for l in REF[p]), 250), 1800); c = tg['D'][p][m].sum()/ref; t += .85*WIN[p]*min(c, 1.5); info[p] = c
    for lb, ps, w in ((4, (3,), 1.1), (5, (4,), 1.1), (3, (2, 9, 3, 4), 2.4), (7, (7,), 1.6), (8, (8,), 1.6), (2, (1,), .3), (1, (1, 2, 3, 4), .8), (20, (1, 2, 3, 4), 2.2), (61, (5, 9, 7), .3), (62, (6, 9, 8), .3)):   # and fill them
        if ar[lb] > 20: c = 1-np.isin(r[tg['cov'] == lb], ps).mean(); t += .45*w*c; info[-lb] = c
    t += .25*(r[tg['gap']] > 0).mean()
    kp = pos[KI]+np.einsum('nij,nj->ni', G[KI], KO); e = np.hypot(*(project(kp, q, pos[0], x)[:, :2]-tg['kp']).T); t += kw*np.mean(tg['kw']*np.minimum(e/10, 4)); info['kp'] = e; e2 = np.hypot(*(project(fp, q, pos[0], x)[:, :2]-tg['face']).T); info['face'] = e2; t += .3*np.minimum(e2/8, 6).mean(); dv = view(np.stack([G[7]@-Y, G[7]@Z]), q, np.zeros(3)); info['look'] = np.degrees(np.arccos(np.clip([dv[0]@tg['look'][0], unit(dv[1])@tg['look'][1]], -1, 1))); t += tg['lw']*(.8*(1-dv[0]@tg['look'][0])+.4*(1-dv[1]@tg['look'][1]))
    zl, zr = [P[np.isin(PT, (i,)), 2].min() for i in (7, 8)]; t += min(abs(zl-zr), .5)*.25; t += .3*min(max(S[:, 1].max()-(H-2.5), 0)/4, 2)
    for b_, w_ in tg['flat']: t += .5*w_*(1-(G[B[b_]]@Z)[2])
    up = G[0]@Z; Rv = view(np.eye(3), q, np.zeros(3)); toward = Rv[:, 2]; h_ = toward-up*(toward@up); h_ /= np.linalg.norm(h_)+1e-9   # the belt line sits at his belt
    if tg['belts']: e3 = np.hypot(*(project((pos[0]+up*.07+h_*.12)[None], q, pos[0], x)[0, :2]-tg['belt'].mean(0))); info['belt'] = e3*4; t += tg['bw']*min(e3/8, 4)
    if tg['bh']: b_ = 'hand.'+tg['bh']; k_ = B[b_]; n_ = unit(np.cross(j[k_+4]-j[k_], j[k_+13]-j[k_]))*(1 if tg['bh'] == 'L' else -1); t += .25*(1-(G[k_]@n_)@toward)
    if tg['behind']: h_, k_, g_ = tg['behind']; zz = view(np.stack([pos[B[h_]], pos[B[k_]]]), q, pos[0])[:, 2]; t += 1.5*np.clip(zz[0]-zz[1]+g_, 0, .4)
    t += .35*np.mean(((q-Q0)/(QHI-QLO))[2:]**2); return (t, info, r) if full else t
def prior(s): u = s[:NT]; return .22*np.mean(u**2)+.1*np.mean(np.maximum(np.abs(u)-.7, 0)**2)*10
_C = {}
def tgt(n):
    if n not in _C: _C[n] = target(n)
    return _C[n]
def pose_job(a):
    n, s, q0, x0, sig, it, seed = a; bd = body(s); tg = tgt(n); lo, hi = np.concatenate([QLO, XLO]), np.concatenate([QHI, XHI]); lo[0], hi[0] = q0[0]-40, q0[0]+40; v0 = np.clip(np.concatenate([q0, x0]), lo, hi); r = np.random.default_rng(seed)
    if seed >= 100: v0 = np.clip(v0+r.normal(size=len(v0))*(hi-lo)*.05, lo, hi)
    f = lambda v: loss(bd, tg, v[:len(PN)], v[len(PN):]); b = cma(f, v0, lo, hi, sig, it, 26, seed); return n, b[0], b[1][:len(PN)], b[1][len(PN):]
GR = [('nkf nks nkt hdf hds hdt'.split(), 8), ('cluL clfL upfL upsL uptL elbL fotL habL hafL gripL'.split(), 9), ('cluR clfR upfR upsR uptR elbR fotR habR hafR gripR'.split(), 9), ('thfL thsL thtL kneL anfL ansL antL toeL'.split(), 9), ('thfR thsR thtR kneR anfR ansR antR toeR'.split(), 9), ('lean tilt turn spf sps spt chf chs cht'.split(), 5), ('X0 X1 X2 lean turn thfL kneL anfL thfR kneR anfR'.split(), 5), ('X0 X1 X2 yaw pitch roll lean tilt turn'.split(), 5)]; ALLN = PN+['X0', 'X1', 'X2', 'X3']; NP = len(PN)
SC = {1: 1.12, 2: 1.22, 3: .92}
def limb_job(a):
    n, s, q, x, seed, it = a; bd = body(s); tg = tgt(n); q = q.copy(); r = np.random.default_rng(seed); z = np.concatenate([q, x]); LO, HI = np.concatenate([QLO, XLO]), np.concatenate([QHI, XHI]); LO[0], HI[0] = q[0]-30, q[0]+30; G_ = GR
    if seed in SC: z[NP:NP+3] = [x[0]*SC[seed], 144+(x[1]-144)*SC[seed], H*.96+(x[2]-H*.96)*SC[seed]]; G_ = GR[-2:]+GR   # try him drawn larger or smaller
    b = loss(bd, tg, z[:NP], z[NP:])
    for names, sp in G_:
        ii = [ALLN.index(k) for k in names]; lo, hi = LO[ii], HI[ii]; wide = 'X0' in names
        def f(v): w = z.copy(); w[ii] = v; return loss(bd, tg, w[:NP], w[NP:])
        c = cma(f, np.clip(z[ii]+r.normal(size=len(ii))*(hi-lo)*(.02 if wide else .12)*(seed > 0), lo, hi), lo, hi, .05 if wide else .16, it, 14, seed+11)
        if c[0] < b: b = c[0]; z[ii] = c[1]
    return n, b, z[:NP], z[NP:]
def shape_eval(a): s, qs, xs = a; bd = body(s); return np.mean([loss(bd, tgt(n), qs[n], xs[n]) for n in NAMES])+prior(s)
def shape_step(pool, s, qs, xs, it, sig, seed):
    ev = lambda vs: pool.map(shape_eval, [(v, qs, xs) for v in vs], chunksize=2); return cma(lambda v: ev([v])[0], s, SLO, SHI, sig, it, 40, seed, many=ev)
def save(path, s, qs, xs): json.dump(dict(shape=dict(zip(SN, map(float, s))), pose={n: dict(zip(PN, map(float, qs[n]))) for n in NAMES}, cam={n: list(map(float, xs[n])) for n in NAMES}), open(path, 'w'), indent=0)
def load(path):
    d = json.load(open(path)); s = np.clip([d['shape'].get(k, SHAPE[k][0]) for k in SN], SLO, SHI); g = lambda n: d['pose'][n] if isinstance(d['pose'][n], dict) else dict(zip(d['pn'], d['pose'][n])); return s, {n: np.clip([g(n).get(k, POSE[k][0]) for k in PN], QLO, QHI) for n in NAMES}, {n: np.array(d['cam'][n]) for n in NAMES}
def report(s, qs, xs):
    bd = body(s); L = []
    for n in NAMES: t, i, _ = loss(bd, tgt(n), qs[n], xs[n], True); L.append(t); print(f"{n:11s} {t:.3f} out: head {i[1]:.2f} torso {i[2]:.2f} armL {i[3]:.2f} armR {i[4]:.2f} legs {i[5]:.2f} {i[6]:.2f} feet {i[7]:.2f} {i[8]:.2f} | empty: armL {i.get(-4, 0):.2f} armR {i.get(-5, 0):.2f} shirt {i[-3]:.2f} | joints {i['kp'].mean()*4:.0f}px face {i['face'].mean()*4:.0f}px look {i['look'][0]:.0f} {i['look'][1]:.0f} deg")
    print('mean', round(np.mean(L), 4), 'slider cost', round(prior(s), 3))
SHORTS = None
def shorts(v, j):
    z0, z1 = j[B['shin.L']][2], j[B['pelvis']][2]; w = WT[:, [B[b] for b in BONES if b.split('.')[0].rstrip('0123456789-') in ('fore', 'hand', 'finger', 'upper')]].sum(1); t = np.minimum(v[:, 2]-(z0+(z1-z0)*.42), z1+.075-v[:, 2]); t[w > .4] = -1; return t
def big(a): n, s, q, x, mix = a; v, j = build(s); P, pos, G = skin(v, j, q); im, ix = shade(view(P, q, pos[0]), 1152, 1024, x[:3]*4, x[3], tint=shorts(v, j)); d = cv2.imread(f'../targets/{n}.png'); return d, im, cv2.addWeighted(d, .55, im, .45, 0)
def sheet(path, s, qs, xs):
    with Pool(6) as p: A = p.map(big, [(n, s, qs[n], xs[n], 0) for n in NAMES])
    cv2.imwrite(path, cv2.resize(np.vstack([np.hstack([np.vstack(a) for a in A[:3]]), np.hstack([np.vstack(a) for a in A[3:]])]), None, fx=.5, fy=.5, interpolation=cv2.INTER_AREA)); [cv2.imwrite(path.replace('.png', f' {n}.png'), a[1]) for n, a in zip(NAMES, A)]
if __name__ == '__main__':
    ONLY = os.environ['ONLY'].split(',') if 'ONLY' in os.environ else NAMES; c = sys.argv[1]; t0 = time.time(); os.makedirs('out', exist_ok=True)
    if c == 'climb':   # climb in out rounds pose_iters shape_iters sigma starts
        s, qs, xs = load(sys.argv[2]); R, pi_, si = map(int, sys.argv[4:7]); sg = float(sys.argv[7]); st = int(sys.argv[8]) if len(sys.argv) > 8 else 3
        with Pool(int(os.environ.get('POOL', 20))) as p:
            for k in range(R):
                bd = body(s); best = {n: loss(bd, tgt(n), qs[n], xs[n]) for n in NAMES}
                for n, l, q, x in p.map(pose_job, [(n, s, qs[n], xs[n], sg*(.5, 1.3, .9, 1.3, 1.6)[i % 5]*.75**k, pi_, i+(100 if i > 1 else 0)+k*1000*(i <= 1)) for i in range(st) for n in NAMES], chunksize=1):
                    if l < best[n]: best[n] = l; qs[n], xs[n] = q, x
                b = shape_step(p, s, qs, xs, si, .12*.8**k, k); s = b[1]; print(k, 'poses', round(np.mean(list(best.values())), 4), 'with body', round(b[0], 4), round(time.time()-t0), 's', flush=True)
        save(sys.argv[3], s, qs, xs); report(s, qs, xs)
    if c == 'limbs':   # limbs in out starts iters
        s, qs, xs = load(sys.argv[2])
        with Pool(int(os.environ.get('POOL', 20))) as p: R = p.map(limb_job, [(n, s, qs[n], xs[n], k, int(sys.argv[5])) for k in range(int(sys.argv[4])) for n in ONLY], chunksize=1)
        for n in ONLY: b = min((r for r in R if r[0] == n), key=lambda r: r[1]); qs[n], xs[n] = b[2], b[3]
        save(sys.argv[3], s, qs, xs); report(s, qs, xs)
    if c == 'sheet': s, qs, xs = load(sys.argv[2]); report(s, qs, xs); sheet('out/'+sys.argv[3]+'.png', s, qs, xs)
    print(round(time.time()-t0), 's')

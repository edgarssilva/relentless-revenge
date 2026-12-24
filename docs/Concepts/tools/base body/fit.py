"""Hill climb. Loss compares marked body parts of the drawing with the model's own parts, pixel by pixel."""
import os; os.environ.update(OMP_NUM_THREADS='1', OPENBLAS_NUM_THREADS='1', NUMBA_NUM_THREADS='1')
import numpy as np, sys, json, time, cv2
from multiprocessing import Pool
from scipy.ndimage import distance_transform_edt as edt
from body import *; from ras import *; from targets import labels, legs, K, NAMES
W, H = 288, 256; cv2.setNumThreads(1)
WT = np.array([0, 1.3, 1.6, 1.3, 1.1, 1.1, 1.5, .9, .9])
KJ = dict(head=(4, (0, -.02, .09)), neck=(3, (0, 0, 0)), pelvis=(0, (0, 0, 0)), ls=(6, 0), rs=(10, 0), le=(7, 0), re=(11, 0), lw=(8, 0), rw=(12, 0), lk=(14, 0), rk=(17, 0), la=(15, 0), ra=(18, 0), lt=(19, 't'), rt=(20, 't'))
# exact spots on the cloth: hood brow, hood peak, shoulder cloth corners (his left, his right)
SPOT = {'front hit1': ((470,103),(648,50),(1005,250),(472,285),(600,288)), 'front hit3': ((403,198),(568,163),(818,333),(318,342),(535,372)), 'back run1': ((205,95),(362,22),(240,262),(606,233),(256,230)), 'back hit3': ((358,103),(520,57),(333,306),(655,178),(392,249)), 'back ready': ((290,58),(362,20),(265,214),(640,125),(266,200)), 'front idle': ((185,133),(345,52),(660,288),(203,335),(356,318))}
# both ends of the belt on the page (left, right) and the lowest point of the shoulder cloth in front
BELT = {'front hit1': ((696,455),(902,446)), 'front hit3': ((478,470),(706,476)), 'back run1': ((474,460),(586,415)), 'back hit3': ((506,495),(737,486)), 'back ready': ((504,352),(690,274)), 'front idle': ((390,441),(615,431))}
BACK = {'back ready': (470,165), 'back run1': (575,250)}   # middle of the back hem
CHIN = {'front hit3': (500,435), 'front hit1': (613,303), 'front idle': (351,333)}
# empty page behind the hood, between its peak and the shoulders: the notch must stay open
GAP = {'front hit1': [(656,50),(657,98),(692,136),(702,122),(725,104),(757,128),(790,60)], 'front hit3': [(572,160),(573,213),(587,230),(650,232),(670,160)], 'back run1': [(366,22),(350,90),(388,98),(376,135),(395,119),(415,131),(425,121),(490,118),(490,22)], 'back hit3': [(524,55),(503,116),(545,148),(534,180),(560,160),(580,173),(630,165),(640,55)], 'back ready': [(366,20),(364,58),(410,85),(442,82),(446,100),(510,88),(510,20)], 'front idle': [(349,50),(383,122),(450,126),(490,50)]}
CROTCH = {'front hit1': (775,640), 'front hit3': (585,652), 'back run1': (503,640), 'back hit3': (640,692), 'front idle': (487,605)}   # where the two legs part
TOEW = np.array([1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1.5, 1.5, 4, 4.]); TOEW /= TOEW.mean()
def spots(part): i = part.index('hood'); c = part.index('cowl'); return i, c
DROP = {'finger.L', 'finger.R', 'thumb.L', 'thumb.R', 'loop'}
@nb.njit(cache=True, fastmath=True)
def raster_fast(P, T, W, H):
    ix = np.full((H, W), -1, np.int32); zb = np.full((H, W), np.float32(-1e9), np.float32)
    for t in range(len(T)):
        a, b, c = T[t]; ax, ay, az = P[a]; bx, by, bz = P[b]; cx, cy, cz = P[c]; ar = (bx-ax)*(cy-ay)-(by-ay)*(cx-ax)
        if abs(ar) < 1e-6: continue
        x0 = max(0, int(np.ceil(min(ax, bx, cx)-.5))); x1 = min(W-1, int(np.floor(max(ax, bx, cx)-.5))); y0 = max(0, int(np.ceil(min(ay, by, cy)-.5))); y1 = min(H-1, int(np.floor(max(ay, by, cy)-.5)))
        if x1 < x0 or y1 < y0: continue
        ia = np.float32(1)/ar; dux = (by-cy)*ia; duy = (cx-bx)*ia; dvx = (cy-ay)*ia; dvy = (ax-cx)*ia; px = x0+np.float32(.5); py = y0+np.float32(.5)
        u0 = ((bx-px)*(cy-py)-(by-py)*(cx-px))*ia; v0 = ((cx-px)*(ay-py)-(cy-py)*(ax-px))*ia; dz = dux*(az-cz)+dvx*(bz-cz)
        for y in range(y0, y1+1):
            u = u0; v = v0; z = cz+u*(az-cz)+v*(bz-cz)
            for x in range(x0, x1+1):
                if u >= 0 and v >= 0 and u+v <= 1 and z > zb[y, x]: zb[y, x] = z; ix[y, x] = t
                u += dux; v += dvx; z += dz
            u0 += duy; v0 += dvy
    return ix, zb
def slim(shape):
    """the same body without ink lines and fingers, for scoring only"""
    FAST[0] = True; V, Q, lab, Wt, j, part = build(shape); FAST[0] = False; k = (lab < 10) & np.array([x not in DROP for x in part]); Q = Q[k]; u, inv = np.unique(Q, return_inverse=True)
    pt = [x for x, y in zip(part, k) if y]; lb = lab[k].copy(); lb[[x in ('leg.L', 'cuff.L') for x in pt]] = 16; lb[[x in ('leg.R', 'cuff.R') for x in pt]] = 26
    return V[u], inv.reshape(Q.shape), lb, Wt[u], j, pt
def target(n):
    a = labels(n); d = np.stack([np.minimum(edt(~np.isin(a, (l, 20) if l in (1, 3) else (l,))), 45)/45 for l in range(1, 9)]).astype(np.float32)
    yy, xx = np.mgrid[0:H, 0:W]; mo = []
    for l in range(1, 9): m = a == l; mo.append((m.sum(), xx[m].mean(), yy[m].mean(), xx[m].std(), yy[m].std()) if m.sum() > 20 else (0,)*5)
    gp = np.zeros((1024, 1152), np.uint8); cv2.fillPoly(gp, [np.array(GAP[n], np.int32)], 1); gm = (gp[2::4, 2::4] > 0) & (a == 0); lg = legs(n).astype(np.int16); lg[gm] = 9; kn = list(KJ); return dict(gn=max(gm.sum(), 1), g=lg, a=a.astype(np.int16), d=d, mo=np.array(mo), kj=np.array([KJ[k][0] for k in kn]), ko=[KJ[k][1] for k in kn], kp=np.array([K[n][k] for k in kn])/4., sp=np.array(SPOT[n])/4., belt=np.array(BELT[n])/4., chin=np.array(CHIN[n])/4. if n in CHIN else None, back=np.array(BACK[n])/4. if n in BACK else None, crotch=np.array(CROTCH[n])/4. if n in CROTCH else None)
@nb.njit(cache=True, fastmath=True)
def compare(ix, lab, m, a, d, g):
    """returns per label: overlap, rendered area, target area, distance cost, sums for moments"""
    o = np.zeros((9, 8)); H, W = a.shape
    for y in range(H):
        for x in range(W):
            t = a[y, x]
            if t == 255: continue
            i = ix[y, x]; r = lab[i % m] % 10 if i >= 0 else 0
            if r == 9: r = 6 if t == 6 else 3
            if t == 20: t = r if (r == 1 or r == 3) else 3
            if t: o[t, 2] += 1
            if r:
                if g[y, x] == 9: o[0, 1] += 1
                o[r, 1] += 1; o[r, 3] += d[r-1, y, x]; o[r, 4] += x; o[r, 5] += y; o[r, 6] += x*x; o[r, 7] += y*y
                if r == t:
                    o[r, 0] += 1
                    if r == 6 and lab[i % m] > 10 and lab[i % m]//10 != g[y, x]: o[0, 0] += 1
    return o
NQ = len(PN)
def screen(body, q, x):
    V, Q, lab, Wt, j, part = body; P, pos, G = skin(V, Wt, j, q); c = view(P, q, pos[0]); k = x[3]; f = 1/(1-c[:, 2]*k); S = np.stack([c[:, 0]*f*x[0]+x[1], c[:, 1]*f*x[0]+x[2], c[:, 2]], 1).astype(np.float32); return S, pos, G, P
_I = {}
def spot_ids(body):
    k = len(body[0])
    if k not in _I: Q, part = body[1], body[5]; h = Q[part.index('hood')].min(); c = Q[part.index('cowl')].min(); _I[k] = np.array([h+2*13+6, h+(2+4)*13+6, c+6*28+7, c+6*28+21, h+2*13+0]); _I['b'] = Q[part.index('belt')].min(); _I['c'] = c+6*28; _I['s'] = Q[part.index('seat')].min()
    return _I[k]
def loss(body, T, tg, q, x, kw=.15, full=False, lw=None, sw=.18):
    S, pos, G, P = screen(body, q, x); ix, _ = raster_fast(S, T, W, H); lab = body[2]; o = compare(ix, lab, len(lab), tg['a'], tg['d'], tg['g'])
    inter, ra, ta = o[1:, 0], o[1:, 1], o[1:, 2]; iou = inter/np.maximum(ra+ta-inter, 1); w = (WT[1:] if lw is None else lw)*(ta > 20); w = w/w.sum(); dist = o[1:, 3]/np.maximum(ta, 60)
    n = np.maximum(ra, 1); mx, my = o[1:, 4]/n, o[1:, 5]/n; sx, sy = np.sqrt(np.maximum(o[1:, 6]/n-mx**2, 0)), np.sqrt(np.maximum(o[1:, 7]/n-my**2, 0)); mo = tg['mo']
    cen = np.where(ra > 5, np.minimum(np.hypot(mx-mo[:, 1], my-mo[:, 2])/40+np.hypot(sx-mo[:, 3], sy-mo[:, 4])/40, 1.5), 1.5)
    kp = np.zeros((len(tg['kj']), 3))
    for i, (b, of) in enumerate(zip(tg['kj'], tg['ko'])): kp[i] = pos[b] if isinstance(of, int) else pos[b]+G[b]@(np.array([0, -body[4][15 if b < 19 else 0][2]*0-.1, .0]) if isinstance(of, str) else np.array(of))
    c = view(kp, q, pos[0]); f = 1/(1-c[:, 2]*x[3]); e = np.hypot(c[:, 0]*f*x[0]+x[1]-tg['kp'][:, 0], c[:, 1]*f*x[0]+x[2]-tg['kp'][:, 1])
    sp = np.hypot(*(S[spot_ids(body), :2]-tg['sp']).T); v = q-Q0; prior = np.mean((v[2:]/(QHI-QLO)[2:])**2)*.25; zl, zr = [P[body[1][lab == l].ravel(), 2].min() for l in (7, 8)]; ground = min(abs(zl-zr), .5)*.12
    t = (w*(1-iou)).sum()+.5*(w*np.minimum(dist, 1.5)).sum()+.06*np.minimum(dist*(ta <= 20), 3).sum()+.25*(w*cen).sum()+kw*np.mean(TOEW*np.minimum(e/18, 3))+sw*np.mean(np.minimum(sp/8, 4)*(1.2, 1.2, .8, .8, 1.2))+prior+ground+.8*o[0, 0]/max(o[6, 2], 1)+.12*o[0, 1]/tg['gn']
    bs = S[_I['b']+16:_I['b']+32, :2]; be = np.stack([bs[bs[:, 0].argmin()], bs[bs[:, 0].argmax()]]); t += .07*np.minimum(np.hypot(*(be-tg['belt']).T)/6, 4).mean()
    if tg['crotch'] is not None: t += .03*min(np.hypot(*(S[_I['s']:_I['s']+16, :2].mean(0)-tg['crotch']))/6, 6)
    if tg['back'] is not None and sw: t += .04*min(np.hypot(*(S[_I['c']+14, :2]-tg['back']))/6, 9)
    if tg['chin'] is not None and sw: t += .03*min(np.hypot(*(S[_I['c'], :2]-tg['chin']))/6, 9)
    return (t, iou, o) if full else t
def cma(f, x0, lo, hi, sig, iters, pop, seed, stop=1e-5, many=None):
    """small full CMA-ES in box-scaled space"""
    r = np.random.default_rng(seed); n = len(x0); sc = (hi-lo); m = (x0-lo)/sc; mu = pop//2; w = np.log(mu+.5)-np.log(np.arange(1, mu+1)); w /= w.sum(); me = 1/(w**2).sum()
    cs = (me+2)/(n+me+5); ds = 1+2*max(0, np.sqrt((me-1)/(n+1))-1)+cs; cc = (4+me/n)/(n+4+2*me/n); c1 = 2/((n+1.3)**2+me); cm = min(1-c1, 2*(me-2+1/me)/((n+2)**2+me)); ch = np.sqrt(n)*(1-1/(4*n)+1/(21*n*n))
    C = np.eye(n); ps = np.zeros(n); pc = np.zeros(n); Bm = np.eye(n); D = np.ones(n); s = sig; best = (f(x0), x0.copy())
    for it in range(iters):
        zc = r.normal(size=(pop, n)); y = zc*D@Bm.T; X = m+s*y; Xc = np.clip(X, 0, 1); F = np.array([f(lo+sc*a) for a in Xc] if many is None else many([lo+sc*a for a in Xc]))+.5*((X-Xc)**2).sum(1); i = np.argsort(F)
        a = Xc[i[0]]
        if F[i[0]] < best[0]: best = (F[i[0]], lo+sc*a)
        yw = w@y[i[:mu]]; m = m+s*yw; ps = (1-cs)*ps+np.sqrt(cs*(2-cs)*me)*(Bm@(Bm.T@yw/D)); hs = np.linalg.norm(ps)/np.sqrt(1-(1-cs)**(2*(it+1))) < (1.4+2/(n+1))*ch; pc = (1-cc)*pc+hs*np.sqrt(cc*(2-cc)*me)*yw
        C = (1-c1-cm)*C+c1*(np.outer(pc, pc)+(1-hs)*cc*(2-cc)*C)+cm*(y[i[:mu]].T*w)@y[i[:mu]]; s *= np.exp((cs/ds)*(np.linalg.norm(ps)/ch-1))
        if it % 8 == 0: C = (C+C.T)/2; D2, Bm = np.linalg.eigh(C); D = np.sqrt(np.maximum(D2, 1e-12))
        if s*D.max() < stop: break
    return best
XLO, XHI = np.array([90., 60, 40, .0]), np.array([190., 230, 220, .2])
def yaw0(n): return -30. if n.startswith('front') else (-95. if 'run1' in n else -130.)
def pose_job(a):
    n, shape, q0, x0, sig, iters, seed, kw = a; tg = target(n); body = slim(shape); T = tris(body[1])
    if q0 is None:
        r = np.random.default_rng(seed); q0 = Q0+r.normal(size=NQ)*(QHI-QLO)*.05*(seed > 0); q0[PI['yaw']] = yaw0(n)+r.normal()*15; q0[PI['lean']] = 25; q0 = np.clip(q0, QLO, QHI); k = tg['kp']; x0 = np.array([130, k[2, 0], k[2, 1], .12])
    lo, hi = np.concatenate([QLO, XLO]), np.concatenate([QHI, XHI]); lo[0], hi[0] = yaw0(n)-55, yaw0(n)+55
    f = lambda v: loss(body, T, tg, v[:NQ], v[NQ:], kw); v0 = np.clip(np.concatenate([q0, x0]), lo, hi)
    if iters > 500 and sig > .1: b = cma(lambda v: loss(body, T, tg, v[:NQ], v[NQ:], .8), v0, lo, hi, sig, iters//2, 26, seed); v0 = b[1]; sig = .06; iters //= 2
    b = cma(f, v0, lo, hi, sig, iters, 26, seed+7); return n, b[0], b[1][:NQ], b[1][NQ:]
_S = {}
def shape_eval(a):
    shape, qs, xs = a
    if 't' not in _S: _S['t'] = {n: target(n) for n in NAMES}
    body = slim(shape); T = tris(body[1]); return sum(loss(body, T, _S['t'][n], qs[n], xs[n], .1) for n in NAMES)/len(NAMES)
def shape_step(pool, shape, qs, xs, iters, sig, seed, pop=48):
    """ask/tell in parallel: one worker evaluates one body in all six drawings"""
    r = np.random.default_rng(seed); n = len(shape); sc = SHI-SLO; m = (shape-SLO)/sc; D = np.full(n, sig); best = (pool.apply(shape_eval, ((shape, qs, xs),)), shape); mu = pop//4; w = np.log(mu+.5)-np.log(np.arange(1, mu+1)); w /= w.sum(); s0 = (S0-SLO)/sc
    for it in range(iters):
        X = np.clip(m+r.normal(size=(pop, n))*D, 0, 1); F = np.array(pool.map(shape_eval, [(SLO+sc*x, qs, xs) for x in X], chunksize=2))+.05*((X-s0)**2).mean(1); i = np.argsort(F)
        if F[i[0]] < best[0]: best = (F[i[0]], SLO+sc*X[i[0]])
        new = w@X[i[:mu]]; D = .8*D+.2*np.sqrt(w@(X[i[:mu]]-m)**2)*1.15; m = .3*m+.7*new
    return best
GROUP = {   # shape numbers, pose numbers, weights of hood head shirt armL armR trousers bootL bootR
 'head': ('browy browz peaky peakz napey napez throaty throatz hoodw hoodn hoodo bump notch fan hairl hairy hairz headr neck collar'.split(), 'nkf nks nkt hdf hds hdt'.split(), np.array([1.6, 2.2, .5, .1, .1, .1, .1, .1]), .4),
 'cloth': ('shw shz shy ribw ribd chestw chestf chestb trap delt sleeve sleevel cowlx cowlf cowlb cowlzs cowlzf cowlzb cowlup cowlp cowlq cowlv upper bicep'.split(), 'spf sps spt chf chs cht cluL clfL cluR clfR cdL cfL cdR cfR cfF cfB upfL upsL upfR upsR elbL elbR'.split(), np.array([1.6, .6, 1.6, 1.1, 1.1, .4, .1, .1]), .3),
 'legs': ('thigh shin ankle hipw hipd hipx seat thighr kneer drape kneef blouse cuffr cuffz inseam bootr anklr footl heel footw footh toew waistw waistd'.split(), 'thfL thsL thtL kneL anfL ansL antL toeL thfR thsR thtR kneR anfR ansR antR toeR'.split(), np.array([.1, .1, .4, .1, .1, 2., 2.2, 2.2]), .05)}
def joint_eval(a):
    shape, qs, xs, lw, sw = a
    if 't' not in _S: _S['t'] = {n: target(n) for n in NAMES}
    body = slim(shape); T = tris(body[1]); return sum(loss(body, T, _S['t'][n], qs[n], xs[n], .4 if sw == .05 else .1, False, lw, sw) for n in NAMES)/len(NAMES)
def joint(pool, g, shape, qs, xs, iters, sig, pop=54, seed=1):
    sk, pk, lw, sw = GROUP[g]; si = [SN.index(k) for k in sk]; pi_ = [PI[k] for k in pk]; lo = np.concatenate([SLO[si]]+[QLO[pi_]]*6); hi = np.concatenate([SHI[si]]+[QHI[pi_]]*6)
    def un(v):
        s = shape.copy(); s[si] = v[:len(si)]; q = {}; r = v[len(si):].reshape(6, -1)
        for i, n in enumerate(NAMES): q[n] = qs[n].copy(); q[n][pi_] = r[i]
        return s, q
    ev = lambda vs: pool.map(joint_eval, [(*un(v), xs, lw, sw) for v in vs], chunksize=3); v0 = np.clip(np.concatenate([shape[si]]+[qs[n][pi_] for n in NAMES]), lo, hi); a = ev([v0])[0]
    b = cma(lambda v: ev([v])[0], v0, lo, hi, sig, iters, pop, seed, many=ev); print(g, round(a, 4), '->', round(b[0], 4), flush=True); return un(b[1])
FK = ['anf', 'ans', 'ant', 'toe', 'kne', 'tht']
def foot_job(a):
    n, shape, q, x, s = a; tg = target(n); body = slim(shape); T = tris(body[1]); ii = [PI[k+s] for k in FK]; l = 7 if s == 'L' else 8; lw = np.full(8, .02); lw[5] = .6; lw[l-1] = 1.5; lo, hi = QLO[ii].copy(), QHI[ii].copy(); lo[4] = max(lo[4], q[ii[4]]-14); hi[4] = min(hi[4], q[ii[4]]+14); lo[5] = max(lo[5], q[ii[5]]-20); hi[5] = min(hi[5], q[ii[5]]+20)
    if n == 'back ready' and s == 'L': lo[3] = 50   # pushes off his bent toes
    tj = list(KJ).index('lt' if s == 'L' else 'rt'); tw = np.array(tg['kp'][tj])
    def f(v): w = q.copy(); w[ii] = v; b = body[4]; S, pos, G, P = screen(body, w, x); j_ = 19 if s == 'L' else 20; c = view((pos[j_]+G[j_]@np.array([0, -.1*shape[SN.index('footl')]/.25, 0]))[None], w, pos[0]); g = 1/(1-c[:, 2]*x[3]); d = np.hypot(c[0, 0]*g[0]*x[0]+x[1]-tw[0], c[0, 1]*g[0]*x[0]+x[2]-tw[1]); return loss(body, T, tg, w, x, 0., False, lw, 0.)+.02*min(d, 25)
    v0 = np.clip(q[ii], lo, hi); a0 = f(v0); b = min((cma(f, np.clip(v0+np.random.default_rng(k).normal(size=6)*18*(k > 0) if k < 3 else np.array([(-10, 0, 0, 62, v0[4], v0[5]), (20, 0, 0, 65, v0[4], v0[5]), (20, 12, 20, 60, v0[4], v0[5]), (20, -12, -20, 60, v0[4], v0[5])][k-3]), lo, hi), lo, hi, .2, 70, 16, k) for k in range(7)), key=lambda t: t[0]); return n, s, b[1], a0, b[0]
HK = ['nkf', 'nks', 'nkt', 'hdf', 'hds', 'hdt']
def head_job(a):
    n, shape, q, x, k = a; tg = target(n); body = slim(shape); T = tris(body[1]); ii = [PI[z] for z in HK]; lw = np.full(8, .02); lw[0] = 1.3; lw[1] = 1.4; lw[2] = .2; lo, hi = np.maximum(QLO[ii], q[ii]-22), np.minimum(QHI[ii], q[ii]+22)   # small turns only, so he never looks the wrong way
    def f(v): w = q.copy(); w[ii] = v; return loss(body, T, tg, w, x, 0., False, lw, .6)
    r = np.random.default_rng(k); v0 = np.clip(q[ii]+r.normal(size=6)*(14, 14, 30, 14, 14, 30)*(k > 0), lo, hi); b = cma(f, v0, lo, hi, .2, 80, 14, k); return n, b[0], b[1], f(q[ii])
AK = ['clu', 'clf', 'upf', 'ups', 'upt', 'elb', 'fot', 'hab', 'haf', 'cd', 'cf']
def arm_job(a):
    n, shape, q, x, s, k = a; tg = target(n); body = slim(shape); T = tris(body[1]); ii = [PI[z+s] for z in AK]; l = 3 if s == 'L' else 4; lw = np.full(8, .02); lw[l] = 1.5; lw[2] = .8; lw[0] = .8; lo, hi = QLO[ii], QHI[ii]; m_ = [list(KJ).index(s.lower()+z) for z in 'ew']; js = (7, 8) if s == 'L' else (11, 12)
    def f(v):
        w = q.copy(); w[ii] = v; S, pos, G, P = screen(body, w, x); c = view(pos[list(js)], w, pos[0]); g = 1/(1-c[:, 2]*x[3]); d = np.hypot(c[:, 0]*g*x[0]+x[1]-tg['kp'][m_, 0], c[:, 1]*g*x[0]+x[2]-tg['kp'][m_, 1]); return loss(body, T, tg, w, x, 0., False, lw, .18)+.012*np.minimum(d, 25).sum()
    r = np.random.default_rng(k); v0 = np.clip(q[ii]+r.normal(size=11)*(6, 8, 30, 20, 40, 25, 30, 10, 10, 8, 8)*(k > 0), lo, hi); b = cma(f, v0, lo, hi, .15, 90, 16, k); return n, s, b[0], b[1], f(q[ii])
def save(path, shape, qs, xs, note=None): json.dump(dict(shape=dict(zip(SN, map(float, shape))), pose={n: list(map(float, qs[n])) for n in NAMES}, cam={n: list(map(float, xs[n])) for n in NAMES}, pn=PN, note=note), open(path, 'w'))
def load(path):
    d = json.load(open(path)); shape = np.clip(np.array([d['shape'].get(k, SHAPE[k][0]) for k in SN]), SLO, SHI); qs = {}
    for n in NAMES: o = dict(zip(d['pn'], d['pose'][n])); qs[n] = np.clip(np.array([o.get(k, POSE[k][0]) for k in PN]), QLO, QHI)
    return shape, qs, {n: np.array(d['cam'][n]) for n in NAMES}
def report(shape, qs, xs):
    body = slim(shape); T = tris(body[1]); out = {}
    for n in NAMES: t, iou, _ = loss(body, T, target(n), qs[n], xs[n], .1, True); out[n] = (t, iou); print(f'{n:11s} {t:.3f}  '+' '.join(f'{k}{100*v:3.0f}' for k, v in zip('hood head shirt armL armR trous bootL bootR'.split(), iou)))
    print('mean loss %.4f  mean overlap %.1f%%' % (np.mean([o[0] for o in out.values()]), 100*np.mean([o[1] for o in out.values()]))); return out
def one(a):
    path, shape, n, q, x = a; cam = (x[0]*4, x[1:3]*4); V, Q, lab, Wt, j, part = build(shape); P, pos, _ = skin(V, Wt, j, q); c = view(P, q, pos[0]); f = 1/(1-c[:, 2:3]*x[3]); S = np.concatenate([c[:, :2]*f*cam[0]+cam[1], c[:, 2:3]], 1); SCALE[0] = PX[0] = cam[0]
    r, _ = ink(S, Q, lab, part, 1152, 1024); cv2.imwrite(path.replace('.png', f' {n}.png'), r); t = cv2.imread(f'targets/{n}.png', 0) if os.path.exists(f'targets/{n}.png') else cv2.imread(f'targets/{n}.src.png', 0); return np.vstack([t, r])
def sheet(path, shape, qs, xs):
    with Pool(6) as p: A = p.map(one, [(path, shape, n, qs[n], xs[n]) for n in NAMES])
    im = np.vstack([np.hstack(A[:3]), np.hstack(A[3:])]); cv2.imwrite(path, cv2.resize(im, None, fx=.6, fy=.6, interpolation=cv2.INTER_AREA))
if __name__ == '__main__':
    cmd = sys.argv[1]; t0 = time.time()
    if cmd == 'start':   # first poses, several starts each, keep the best
        shape = load(sys.argv[5])[0] if len(sys.argv) > 5 else S0; starts = int(sys.argv[3]); iters = int(sys.argv[4])
        with Pool(int(os.environ.get('POOL', 18))) as p: R = p.map(pose_job, [(n, shape, None, None, .18, iters, s, .15) for s in range(starts) for n in NAMES], chunksize=1)
        qs, xs, b = {}, {}, {}
        for n, l, q, x in R:
            print(n, round(l, 3), end=' | ')
            if l < b.get(n, 9): b[n] = l; qs[n] = q; xs[n] = x
        print(); save(sys.argv[2], shape, qs, xs)
    if cmd == 'climb':   # climb in.json out.json rounds pose_iters shape_iters
        shape, qs, xs = load(sys.argv[2]); R, pi_, si = map(int, sys.argv[4:7]); sg = float(sys.argv[7]) if len(sys.argv) > 7 else .05
        with Pool(int(os.environ.get('POOL', 18))) as p:
            for k in range(R):
                b = shape_step(p, shape, qs, xs, si, sg*.8**k, k); shape = b[1]
                for n, l, q, x in p.map(pose_job, [(n, shape, qs[n], xs[n], s_, pi_, 50+k+i, .1) for i, s_ in enumerate((sg*.6, sg*1.4, sg*.25)) for n in NAMES], chunksize=1):
                    tg = target(n); bo = slim(shape); T = tris(bo[1])
                    if l < loss(bo, T, tg, qs[n], xs[n], .1): qs[n], xs[n] = q, x
                print(k, 'after bodies', round(b[0], 4), round(time.time()-t0), 's', flush=True)
        save(sys.argv[3], shape, qs, xs)
    if cmd == 'joint':   # joint in out groups iters sigma
        shape, qs, xs = load(sys.argv[2])
        with Pool(int(os.environ.get('POOL', 18))) as p:
            for g in sys.argv[4].split(','): shape, qs = joint(p, g, shape, qs, xs, int(sys.argv[5]), float(sys.argv[6]))
        save(sys.argv[3], shape, qs, xs); report(shape, qs, xs); print(round(time.time()-t0), 's')
    if cmd == 'combine':   # combine out base group=file ...
        shape, qs, xs = load(sys.argv[3])
        for a in sys.argv[4:]:
            g, fn = a.split('='); s2, q2, _ = load(fn)
            for k in GROUP[g][0]: shape[SN.index(k)] = s2[SN.index(k)]
            for k in GROUP[g][1]:
                for n in NAMES: qs[n][PI[k]] = q2[n][PI[k]]
        save(sys.argv[2], shape, qs, xs); report(shape, qs, xs)
    if cmd == 'feet':   # each foot on its own: ankle, toes and a little knee
        shape, qs, xs = load(sys.argv[2])
        with Pool(12) as p: R = p.map(foot_job, [(n, shape, qs[n], xs[n], s) for n in NAMES for s in 'LR'])
        for n, s, v, a, b in R:
            print(n, s, round(a, 3), '->', round(b, 3)); [qs[n].__setitem__(PI[k+s], x) for k, x in zip(FK, v)]
        save(sys.argv[3], shape, qs, xs); report(shape, qs, xs); print(round(time.time()-t0), 's')
    if cmd == 'swap':   # swap in out names starts iters: legs change sides, then solve those poses again from many starts
        shape, qs, xs = load(sys.argv[2]); ns = sys.argv[4].split(','); J_ = []; rg = np.random.default_rng(3); lg = [k for k in PN if k[-1] in 'LR' and k[:-1] in ('thf', 'ths', 'tht', 'kne', 'anf', 'ans', 'ant', 'toe')]
        for n in ns:
            q = qs[n].copy(); a_ = q.copy()
            for k in (lg if not os.environ.get('SAME') else []): q[PI[k]] = a_[PI[k[:-1]+('R' if k[-1] == 'L' else 'L')]]
            qs[n] = q
            for s in range(int(sys.argv[5])): v = q+rg.normal(size=NQ)*(QHI-QLO)*.07*(s > 0); v[0] = q[0]+rg.normal()*20*(s > 0)-(35*(s % 2) if n.startswith('front') else 0); J_.append((n, shape, np.clip(v, QLO, QHI), xs[n], .12, int(sys.argv[6]), s, .1))
        with Pool(int(os.environ.get('POOL', 20))) as p: Rr = p.map(pose_job, J_, chunksize=1)
        for n in ns: b = sorted((r for r in Rr if r[0] == n), key=lambda r: r[1]); print(n, [round(r[1], 3) for r in b]); qs[n], xs[n] = b[0][2], b[0][3]
        save(sys.argv[3], shape, qs, xs); report(shape, qs, xs); print(round(time.time()-t0), 's')
    if cmd == 'heads':   # only neck and head, many starts
        shape, qs, xs = load(sys.argv[2])
        with Pool(20) as p: R = p.map(head_job, [(n, shape, qs[n], xs[n], k) for k in range(10) for n in NAMES], chunksize=1)
        for n in NAMES: b = min((r for r in R if r[0] == n), key=lambda r: r[1]); print(n, round(b[3], 3), '->', round(b[1], 3)); [qs[n].__setitem__(PI[k], v) for k, v in zip(HK, b[2])]
        save(sys.argv[3], shape, qs, xs); report(shape, qs, xs); print(round(time.time()-t0), 's')
    if cmd == 'arms':   # each arm on its own, many starts
        shape, qs, xs = load(sys.argv[2])
        with Pool(20) as p: R = p.map(arm_job, [(n, shape, qs[n], xs[n], s, k) for n in NAMES for s in 'LR' for k in range(18 if (n, s) == ('front hit1', 'L') else 5)], chunksize=1)
        for n in NAMES:
            for s in 'LR': b = min((r for r in R if r[:2] == (n, s)), key=lambda r: r[2]); print(n, s, round(b[4], 3), '->', round(b[2], 3)); [qs[n].__setitem__(PI[k+s], v) for k, v in zip(AK, b[3])]
        save(sys.argv[3], shape, qs, xs); report(shape, qs, xs); print(round(time.time()-t0), 's')
    if cmd == 'merge':   # merge shape_from out in...
        shape = load(sys.argv[2])[0]; bo = slim(shape); T = tris(bo[1]); qs, xs, b = {}, {}, {}
        for fn in sys.argv[4:]:
            _, q, x = load(fn)
            for n in NAMES:
                l = loss(bo, T, target(n), q[n], x[n], .1)
                if l < b.get(n, 9): b[n] = l; qs[n], xs[n] = q[n], x[n]
        save(sys.argv[3], shape, qs, xs); report(shape, qs, xs)
    if cmd in ('start', 'climb'): report(*load(sys.argv[3] if cmd == 'climb' else sys.argv[2])); print(round(time.time()-t0), 's')
    if cmd == 'sheet': sheet(sys.argv[3], *load(sys.argv[2])); report(*load(sys.argv[2]))

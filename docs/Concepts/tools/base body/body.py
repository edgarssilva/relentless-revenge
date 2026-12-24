"""His base body as clean lofted parts on a skeleton. No cape, no daggers. z is up, he faces -y, his left is +x. About 1.8 units tall."""
import numpy as np
from math import tau, pi

# name: (start, low, high). Shared by every pose.
SHAPE = dict(
 thigh=(.44,.34,.56), shin=(.42,.32,.54), ankle=(.08,.055,.11), hipw=(.10,.07,.15), waist=(.12,.06,.2), spine=(.16,.09,.26), chest=(.21,.13,.32), neck=(.09,.02,.17),
 shw=(.27,.19,.40), shz=(-.08,-.18,.0), shy=(.0,-.05,.05), upper=(.28,.2,.38), fore=(.28,.2,.38), hand=(1.,.85,1.05),
 waistw=(.175,.168,.2), waistd=(.105,.09,.122), ribw=(.22,.15,.31), ribd=(.14,.09,.2), chestw=(.29,.265,.36), chestf=(.14,.1,.2), chestb=(.15,.12,.19), trap=(.15,.08,.27),
 delt=(.08,.072,.09), sleeve=(1.09,1.04,1.18), sleevel=(.32,.27,.36),
 bicep=(.064,.056,.095), elbow=(.046,.034,.052), forem=(.06,.054,.072), wrist=(.026,.02,.028),
 hipd=(.13,.105,.148), hipx=(.16,.11,.26), seat=(.16,.1,.24), thighr=(.14,.12,.18), kneer=(.118,.1,.16), drape=(1.0,.85,1.25), kneef=(1.1,1.0,1.22), blouse=(.118,.1,.145), cuffr=(.08,.07,.095), cuffz=(.45,.2,.68), inseam=(.02,-.05,.07),
 bootr=(.052,.036,.08), anklr=(.038,.03,.044), footl=(.25,.17,.38), heel=(.07,.04,.075), footw=(.05,.032,.075), footh=(.08,.05,.12), toew=(.012,.004,.03),
 browy=(-.05,-.24,.0), browz=(.265,.16,.36), peaky=(.19,.08,.3), peakz=(.225,.14,.36), napey=(.12,.04,.22), napez=(.04,-.08,.16), throaty=(-.13,-.24,.0), throatz=(.05,-.06,.14), hoodw=(.18,.12,.22), hoodn=(.09,.05,.17), hoodo=(.095,.05,.15), bump=(.05,.02,.085), notch=(.34,.24,.46), fan=(.4,.2,.8),
 cowlx=(.09,.03,.14), cowlf=(.03,.0,.14), cowlb=(.03,.0,.08), cowlzs=(-.02,-.07,.05), cowlzf=(-.12,-.18,-.08), cowlzb=(-.15,-.2,-.05), cowlup=(.015,.0,.06), cowlp=(1.3,1.1,3.), cowlq=(1.0,.85,1.12), cowlv=(.02,.0,.08), collar=(.025,.012,.036), collarr=(.12,.085,.18),
 hairl=(.075,.066,.085), hairy=(-.12,-.2,-.04), hairz=(.15,.04,.26), headr=(.092,.075,.12),
)
SN = list(SHAPE); S0 = np.array([SHAPE[k][0] for k in SN]); SLO = np.array([SHAPE[k][1] for k in SN]); SHI = np.array([SHAPE[k][2] for k in SN])

BONES = ['pelvis','spine','chest','neck','head','shoulder.L','upper.L','fore.L','hand.L','shoulder.R','upper.R','fore.R','hand.R','thigh.L','shin.L','foot.L','thigh.R','shin.R','foot.R','toe.L','toe.R','cloth.L','cloth.R','cloth.F','cloth.B']; NB = 25
PARENT = [-1,0,1,2,3, 2,5,6,7, 2,9,10,11, 0,13,14, 0,16,17, 15,18, 6,10,2,2]
B = {b: i for i, b in enumerate(BONES)}
ARM = np.array([np.sin(np.radians(38)), 0, -np.cos(np.radians(38))])   # rest pose: arms hang out at 38 degrees

def joints(p):
    j = np.zeros((NB, 3)); hip = p['thigh']+p['shin']+p['ankle']
    j[0] = (0, 0, hip+.03); j[1] = (0, .0, hip+.03+p['waist']); j[2] = j[1]+(0, .01, p['spine']); j[3] = j[2]+(0, .0, p['chest']); j[4] = j[3]+(0, -.025, p['neck'])
    for o, s in ((5, 1), (9, -1)):
        d = ARM*(s, 1, 1); j[o] = j[3]+(s*.04, 0, -.05); j[o+1] = j[3]+(s*p['shw'], p['shy'], p['shz']); j[o+2] = j[o+1]+d*p['upper']; j[o+3] = j[o+2]+d*p['fore']
    for o, s in ((13, 1), (16, -1)):
        j[o] = (s*p['hipw'], 0, hip); j[o+1] = (s*(p['hipw']+.015), -.01, hip-p['thigh']); j[o+2] = (s*(p['hipw']+.02), .01, hip-p['thigh']-p['shin'])
    for o, a_, s in ((19, 15, 1), (20, 18, -1)): j[o] = j[a_]+(s*.006, -p['footl']*.5, -p['ankle']+.012)
    j[21], j[22] = j[6], j[10]; j[23] = j[3]+(0, -.08, -.03); j[24] = j[3]+(0, .1, -.03)
    return j

# labels from 10 up are ink lines drawn on that part
LAB = dict(hood=1, head=2, shirt=3, armL=4, armR=5, trousers=6, bootL=7, bootR=8, belt=9)
class M:
    def __init__(s): s.v, s.f, s.lab, s.w, s.n = [], [], [], [], 0; s.part = []; s.pn = []
    def add(s, v, quads, lab, w, part):
        """v (n,3), quads (m,4) index, w list of (bone,weight array n)"""
        n = len(v); W = np.zeros((n, NB))
        for b, x in w: W[:, B[b] if isinstance(b, str) else b] += x
        W /= W.sum(1, keepdims=True); s.v.append(v); s.f.append(quads+s.n); s.lab.append(np.full(len(quads), lab)); s.pn.append(part); s.w.append(W); s.n += n
_q = {}
def tube(rows, cols, closed=True):
    k = (rows, cols, closed)
    if k not in _q:
        c = cols if closed else cols-1; r, a = np.meshgrid(np.arange(rows-1), np.arange(c), indexing='ij'); r, a = r.ravel(), a.ravel(); b = (a+1) % cols
        _q[k] = np.stack([r*cols+a, r*cols+b, (r+1)*cols+b, (r+1)*cols+a], 1)
    return _q[k]
def cap(first, cols, flip):
    """close a ring with quads"""
    h = cols//2; q = [(first+i, first+i+1, first+cols-2-i, first+(cols-1-i)) for i in range(h-1)]
    return np.array([x[::-1] for x in q] if flip else q)
N = 16; ANG = np.arange(N)*tau/N; C, Sn = np.cos(ANG), np.sin(ANG)
def sq(c, e): return np.sign(c)*np.abs(c)**e
def rings(cen, ax, ay, r, e=.85, twist=None):
    """cen (k,3); r (k,4): +x, -x, +y, -y radii along ax, ay"""
    cen, r = np.asarray(cen, float), np.asarray(r, float); k = len(cen); ax = np.broadcast_to(ax, (k, 3)); ay = np.broadcast_to(ay, (k, 3)); c, s = sq(C, e), sq(Sn, e)
    a = np.where(c > 0, r[:, :1], r[:, 1:2])*c; b = np.where(s > 0, r[:, 2:3], r[:, 3:4])*s
    return cen[:, None]+a[..., None]*ax[:, None]+b[..., None]*ay[:, None]
def loft(m, R, lab, w, part, caps=(True, True), flip=False):
    k = len(R); q = tube(k, N)
    if caps[0]: q = np.vstack([q, cap(0, N, False)])
    if caps[1]: q = np.vstack([q, cap((k-1)*N, N, True)])
    if flip: q = q[:, ::-1]
    m.add(R.reshape(-1, 3), q, lab, [(b, np.repeat(np.asarray(x, float), N)) for b, x in w], part)
def mix(t, *ks):   # blend weights: ks = (bone, t position); t array
    out = []; bs = [b for b, _ in ks]; ps = [p for _, p in ks]
    for i, b in enumerate(bs): e = np.zeros(len(bs)); e[i] = 1; out.append((b, np.interp(t, ps, e)))
    return out
X, Y, Z = np.eye(3)
def sst(a, b, x): t = np.clip((x-a)/(b-a), 0, 1); return t*t*(3-2*t)
def field(P, p, J):
    """weights that depend only on where a point sits, so stacked cloth layers bend together"""
    P = P.reshape(-1, 3); z = P[:, 2]; zp, zc, zn = J['pelvis'][2], J['chest'][2], J['neck'][2]; out = {}
    for sd, S_ in ((1, 'L'), (-1, 'R')):
        S = J['upper.'+S_]; t = (P-S)@(ARM*(sd, 1, 1))/p['upper']; g = sst(.42, .92, P[:, 0]*sd/p['shw'])*sst(-.95, -.3, (z-S[2])/p['upper']*.5+t*.5+.12); u = g*sst(-.4, .22, t); out['upper.'+S_] = u; out['shoulder.'+S_] = (g-u)*.7
    rest = 1-sum(out.values()); a = np.interp(z, [zp+.1, (zp+zc)/2+.02, zc, zn-.02, zn+.05], [0, 1, 2, 2, 3]); nm = ['pelvis', 'spine', 'chest', 'neck']
    for i, n in enumerate(nm): out[n] = rest*np.clip(1-np.abs(a-i), 0, 1)
    return list(out.items())
def bil(G, r, c, wrap):
    R_, C_ = G.shape[:2]; r = np.clip(r, 0, R_-1.0001); r0 = r.astype(int); fr = (r-r0)[:, None]
    if wrap: c = c % C_; c0 = c.astype(int) % C_; c1 = (c0+1) % C_
    else: c = np.clip(c, 0, C_-1.0001); c0 = c.astype(int); c1 = c0+1
    fc = (c-np.floor(c))[:, None]; return (G[r0, c0]*(1-fc)+G[r0, c1]*fc)*(1-fr)+(G[r0+1, c0]*(1-fc)+G[r0+1, c1]*fc)*fr
def strokes(m, G, W, lab, part, lines, wrap=True, width=.007, off=.004, sign=1, n=9):
    """thin tapered ink ribbons that lie on a part: every line is a path of (row, column)"""
    if FAST[0]: return
    k = G.shape[1]; Wg = np.zeros(G.shape[:2]+(NB,))
    for b, x in W: Wg[..., B[b]] += np.repeat(np.asarray(x, float), k).reshape(G.shape[:2]) if np.size(x) == G.shape[0] else np.asarray(x).reshape(G.shape[:2])
    for ln in lines:
        w0 = width
        if isinstance(ln[0], float): w0 = width*ln[0]; ln = ln[1:]
        ln = np.array(ln, float); u = np.linspace(0, len(ln)-1, n); r = np.interp(u, np.arange(len(ln)), ln[:, 0]); c = np.interp(u, np.arange(len(ln)), ln[:, 1]); P = bil(G, r, c, wrap); e = .25
        dr = bil(G, r+e, c, wrap)-bil(G, r-e, c, wrap); dc = bil(G, r, c+e, wrap)-bil(G, r, c-e, wrap); nn = np.cross(dc, dr)*sign; nn /= np.linalg.norm(nn, axis=1, keepdims=True)+1e-9
        T = np.gradient(P, axis=0); T /= np.linalg.norm(T, axis=1, keepdims=True)+1e-9; sd = np.cross(nn, T); LINES.append((part, lab, P.copy(), nn.copy(), w0, bil(Wg, r, c, wrap))); w = w0*np.sin(np.linspace(.35, pi-.06, n))**.8; P = P+nn*off
        V = np.concatenate([P+sd*w[:, None]/2, P-sd*w[:, None]/2]); i = np.arange(n-1); q = np.stack([i, i+n, i+n+1, i+1], 1); q = np.vstack([q, q[:, ::-1]]); ww = bil(Wg, r, c, wrap); m.add(V, q, lab+10, [(b, np.concatenate([ww[:, b]]*2)) for b in range(NB) if ww[:, b].any()], part)

FAST = [False]; WHOLE = [False]; LINES = []
def build(s):
    LINES.clear(); p = dict(zip(SN, s)) if not isinstance(s, dict) else s; j = joints(p); m = M(); J = {b: j[i] for b, i in B.items()}
    # shirt
    zp, zw, zc, zn = J['pelvis'][2], J['spine'][2], J['chest'][2], J['neck'][2]; ww, wd = p['waistw'], p['waistd']
    z = np.array([zp+.02, zp+.064, zw+.03, (zw+zc)/2+.03, zc+.03, zc+(zn-zc)*.45, zc+(zn-zc)*.78, zn-.035, zn-.012])
    rw_ = np.clip(p['ribw'], ww+.5*(p['chestw']-ww), ww+.78*(p['chestw']-ww)); cm_ = (p['chestf']+p['chestb'])/2; rd_ = np.clip(p['ribd'], wd+.2*(cm_-wd), wd+.7*(cm_-wd)); wx = [ww*.96, ww-.002, ww*1.05, rw_, p['chestw']*.97, p['chestw'], p['chestw']*.82, p['trap'], .062]; df = [wd*.93, wd-.012, wd*.94, rd_, p['chestf']*.97, p['chestf'], p['chestf']*.8, .08, .055]; db = [wd*.97, wd+.01, wd*.5+p['chestb']*.5, max(rd_, p['chestb']*.97), p['chestb'], p['chestb']*1.03, p['chestb']*.9, .09, .06]
    cy = np.interp(z, [zp, zw, zc, zn], [0, 0, .01, .0]); R = rings(np.stack([0*z, cy, z], 1), X, Y, np.stack([wx, wx, db, df], 1), .8)
    k_ = len(R); m.add(R.reshape(-1, 3), np.vstack([tube(k_, N), cap(0, N, False), cap((k_-1)*N, N, True)]), 3, field(R, p, J), 'shirt')
    # belt
    zb = zp+.045; R = rings(np.array([(0, 0, zb-.013), (0, 0, zb-.012), (0, 0, zb+.012), (0, 0, zb+.013)]), X, Y, np.array([(ww*.9, ww*.9, wd*.9, wd*.9), (ww+.018, ww+.018, wd+.018, wd+.018), (ww+.018, ww+.018, wd+.018, wd+.018), (ww*.9, ww*.9, wd*.9, wd*.9)]), .8)
    loft(m, R, 9, [('pelvis', np.ones(4))], 'belt', (False, False))
    for d_ in (40, 90, 140, 205, 248, 292, 335):
        dr_ = np.array([np.cos(np.radians(d_)), np.sin(np.radians(d_)), 0]); c_ = np.array([dr_[0]*(ww+.017), dr_[1]*(wd+.017), zb]); tg_ = np.cross(Z, dr_); R = np.array([[c_+dr_*o+tg_*x+Z*z_ for x, z_ in ((-.0035, -.014), (.0035, -.014), (.0035, .014), (-.0035, .014))] for o in (-.01, .008)]); m.add(R.reshape(-1, 3), np.vstack([tube(2, 4), [[4, 5, 6, 7]]]), 6, [('pelvis', np.ones(8))], 'loop')
    for sd, side in ((1, 'L'), (-1, 'R')):
        fl = sd < 0; up, fo, ha, sh = [k+'.'+side for k in ('upper', 'fore', 'hand', 'shoulder')]; a = ARM*(sd, 1, 1); out = np.cross(Y, a)*sd   # out: outer side of the arm
        S, E, Wr = J[up], J[fo], J[ha]; L, F = p['upper'], p['fore']; lab = 4 if sd > 0 else 5
        # sleeve
        d, sl, bi = p['delt'], p['sleeve']*p['bicep'], p['sleevel']; t = np.array([-.55, -.3, -.1, .1, .28, max(bi*.8, .3), max(bi, .34), max(bi, .34)+.004, bi*.8]); rr = np.array([d*1.0, d*1.1, d*1.16, d*1.12, max(d*1.02, sl*1.04), max(d*.92, sl*1.03), sl, sl*.9, sl*.75])
        cen = S+a*L*t[:, None]; cen[0] = S+np.array([-sd*.15, .01, -.05]); cen[1] = S+np.array([-sd*.07, .0, -.03]); axs = np.array([out]*9); axs[0] = Z; axs[1] = (out+Z*1.2)/np.linalg.norm(out+Z*1.2)
        rr[5:8] *= 1.07; R = rings(cen, axs, Y, np.stack([rr, rr, rr*1.08, rr*1.08], 1), .85); lo_ = np.maximum((R[6]-cen[6])@out/rr[6], 0)*.055+np.maximum((R[6]-cen[6])@Y/rr[6], 0)*.055; R[5:9] += np.array([.45, 1, 1, 1])[:, None, None]*lo_[None, :, None]*a; q_ = np.vstack([tube(9, N), cap(0, N, False), cap(8*N, N, True)]); m.add(R.reshape(-1, 3), q_ if fl else q_[:, ::-1], 3, field(R, p, J), 'sleeve.'+side)
        # arm: upper arm, elbow, forearm, wrist
        b, e, f, wr = p['bicep'], p['elbow'], p['forem'], p['wrist']; sl_ = max(p['sleevel'], .34); t = np.array([sl_-.13, sl_-.07, sl_+.03, .66, .9, 1.0, 1.09, 1.24, 1.5, 1.8, 2.0]); rx = np.array([b*.6, b*.72, b*.96, b*1.02, e*.98, e*1.02, e*1.04, f*.94, f*.85, wr*1.15, wr]); ry = np.array([b*.6, b*.76, b*1.0, b*1.08, e*1.04, e*1.0, e*1.1, f*1.03, f*.92, wr*1.05, wr*.92])
        cen = np.where((t <= 1)[:, None], S+a*L*t[:, None], E+a*F*(t-1)[:, None]); cen = cen+Y*np.array([0, 0, -.002, -.004, .004, .006, 0, 0, 0, 0, 0])[:, None]
        R = rings(cen, out, Y, np.stack([rx*1.06, rx*.96, ry, ry], 1), .85); aw = mix(t, (up, .85), (fo, 1.12), (fo, 1.9), (ha, 2.02)); loft(m, R, lab, aw, 'arm.'+side, (True, True), not fl)
        strokes(m, R, aw, lab, 'arm.'+side, [[1.1, (6.0, 11.0), (7.2, 12.0), (8.6, 12.4)], [(5.6, 3.6), (6.8, 4.2), (8.4, 4.0)], [.9, (6.6, 14.2), (8.4, 13.4)], [.8, (7.0, 1.6), (8.6, 2.6)], [.9, (2.6, 12.6), (4.4, 11.6)], [.9, (2.6, 4.0), (4.4, 3.2)], [.8, (6.4, 7.6), (8.0, 7.2)]], sign=-1 if fl else 1, width=.0055)
        # fist: a wedge block, four finger rolls and a thumb
        k = p['hand']; H = Wr; t = np.array([-.03, .01, .04, .09, .12, .13])*k; rx = np.array([wr*.8, .028, .033, .036, .033, .026]); ry = np.array([wr*.75, .034, .043, .047, .046, .04])
        rx[1:] *= k; ry[1:] *= k; R = rings(H+a*t[:, None], out, Y, np.stack([rx, rx, ry, ry], 1), .45); loft(m, R, lab, mix(t, (fo, -.012), (ha, .012)), 'arm.'+side, (True, True), not fl)
        for i in range(0 if FAST[0] else 4):   # fingers curl under the palm (inner side)
            y = (-.036+.024*i)*k; g = [(.124, .012), (.132, -.01), (.12, -.034), (.092, -.047), (.066, -.04)]; r = .0128*k*(1-.06*abs(i-1.2))
            cen = np.array([H+a*(u*k)+out*(v*k)+Y*y for u, v in g]); T = np.gradient(cen, axis=0); T /= np.linalg.norm(T, axis=1, keepdims=True); nrm = np.cross(T, Y)
            R = rings(cen, nrm, Y, np.repeat(np.array([[r, r, r*.98, r*.98]]), 5, 0), .42); loft(m, R, lab, [(ha, np.ones(5))], 'finger.'+side, (True, True), not fl)
        if not FAST[0]:
            for i in range(3):   # dark gaps between the fingers
                y = (-.024+.024*i)*k; P_ = np.array([H+a*(u*k)+out*(v*k)+Y*y for u, v in ((.098, .036), (.132, .026), (.146, .0), (.134, -.034), (.1, -.06))]); LINES.append(('arm.'+side, lab, P_, None, .006, np.repeat(np.eye(NB)[B[ha]][None], 5, 0)))
        if not FAST[0]:
            hb = np.repeat(np.eye(NB)[B[ha]][None], 6, 0); LINES.append(('arm.'+side, lab, np.array([H+a*(.088*k+.006*k*np.sin(i*2.1))+out*(.05*k)+Y*((-.036+.0144*i)*k) for i in range(6)]), None, .0058, hb)); [LINES.append(('arm.'+side, lab, np.array([H+a*(u_*k)+out*(.05*k)+Y*(y_*k*(.6+.4*u_/.08)) for u_ in np.linspace(.03, .08, 6)]), None, .0044, hb)) for y_ in (-.016, .014)]
        g = [(.03, -.01, -.032), (.066, -.03, -.048), (.094, -.05, -.034), (.102, -.057, -.012)]; cen = np.array([H+a*(u*k)+out*(v*k)+Y*(y*k) for u, v, y in g]); T = np.gradient(cen, axis=0); T /= np.linalg.norm(T, axis=1, keepdims=True); n1 = np.cross(T, Y); n1 /= np.linalg.norm(n1, axis=1, keepdims=True); n2 = np.cross(n1, T)
        R = rings(cen, n1, n2, np.array([[.015]*4, [.0145]*4, [.013]*4, [.010]*4])*k, .8); loft(m, R, lab, [(ha, np.ones(4))], 'thumb.'+side, (True, True), not fl)
        # trouser leg
        th, si, ft = [q+'.'+side for q in ('thigh', 'shin', 'foot')]; Hh, Kn, An = J[th], J[si], J[ft]; TL, SL = p['thigh'], p['shin']; tr, kr, bl, cu, cz = p['thighr'], p['kneer'], p['blouse'], p['cuffr'], p['cuffz']
        t = np.array([-.42, -.28, .0, .22, .55, .88, 1.0, 1.1, 1+cz*.45, 1+cz*.74, 1+cz*.88, 1+cz*.93, 1+cz, 1+cz*.96, 1+cz*.7]); n_ = len(t); r = np.array([0, tr*.95, tr, tr*1.0, tr*.5+kr*.5, tr*.1+kr*.9, kr, kr*.7+bl*.3, (kr+bl)/2, bl, bl*.75+cu*.25, cu*1.02, cu*.92, cu*.85, cu*.78])
        cen = np.where((t <= 1)[:, None], Hh+(Kn-Hh)*t[:, None], Kn+(An-Kn)*(t-1)[:, None]); inn = np.interp(t, [0, .2, .6, 2], [1, 1, .3, 0])*p['inseam']; cen[:, 0] -= sd*inn; cen[:, 1] += np.interp(t, [0, .8, 1, 1.4, 2], [.01, 0, -.012, .008, 0])
        rf = r*np.interp(t, [0, .4, .88, 1, 1.1, 1.6], [1.0, .95, .98, p['kneef'], .9, 1]); rb = r*np.interp(t, [-.3, .0, .3, .6, .9, 1.1, 1.3, 1.5], [1.0, 1.0, 1.0+.1*p['drape'], 1.0+.2*p['drape'], 1.0+.28*p['drape'], 1.0+.26*p['drape'], 1.0+.1*p['drape'], 1.0]); rout = r*np.interp(t, [0, .5, 1.3], [1.12, 1.08, 1.04]); rin = r*np.interp(t, [0, .5, 1.3], [1.0, 1.04, 1.0])
        cen[0] = (sd*ww*.5, .003, zp+.038); rout[0], rin[0], rb[0], rf[0] = ww*.5+.006, ww*.5-.004, wd+.006, wd+.006; hx, hd = p['hipx'], p['hipd']; cen[1] = (sd*hx*.5, .004, (zp+.038+Hh[2])/2); rout[1], rin[1], rb[1], rf[1] = (ww+hx)/2-hx*.5+.006, hx*.5-.004, (wd+hd)/2*.99, (wd+hd)/2*.98
        R = rings(cen, X*sd, Y, np.stack([rout, rin, rb, rf], 1), .56); R[:2] = rings(cen[:2], X*sd, Y, np.stack([rout, rin, rb, rf], 1)[:2], .9); lo = np.interp(np.arange(n_), [7, 8, 9, 10, 11], [0, .3, 1, .8, 0]); pt = np.zeros(N); pt[[1, 2, 3, 7, 8, 11, 12]] = (.6, 1.0, .5, .5, .8, .8, .6); pt -= .3
        R = cen[:, None]+(R-cen[:, None])*(1+lo[:, None]*pt*.13)[..., None]; dn = np.array([0, .6, 1., .5, 0, -.4, .1, .7, .9, .2, -.4, .8, .7, .1, -.3, -.1]); R[..., 2] -= lo[:, None]*dn*.02
        # the cuff: an open, loose fold of cloth with corners that kick out over the boot
        cf = np.array([1.5, 1.34, 1.12, 1.08, 1.36, 1.1, 1.15, 1.36, 1.5, 1.28, 1.08, 1.16, 1.46, 1.14, 1.1, 1.32]); cz_ = np.array([.03, .012, -.006, -.014, -.004, -.014, -.004, .014, .034, .01, -.012, -.016, .004, -.018, -.012, .01]); tc = np.array([1+cz*.84, 1+cz*.91, 1+cz*1.02]); cc = Kn+(An-Kn)*(tc-1)[:, None]; cc[:, 1] += .004
        RC = rings(cc, X*sd, Y, np.repeat(np.array([[cu*1.02], [cu*1.16], [cu*1.02]]), 4, 1), .75); RC[1] = cc[1]+(RC[1]-cc[1])*(1+(cf-1)*.4)[:, None]; RC[2] = cc[2]+(RC[2]-cc[2])*cf[:, None]; RC[1, :, 2] += cz_*.5; RC[2, :, 2] += cz_
        q_ = tube(3, N); m.add(RC.reshape(-1, 3), q_[:, ::-1] if fl else q_, 6, [(si, np.ones(3*N))], 'cuff.'+side)
        R[6, 11:14, 1] -= (.006, .02, .006); lw = mix(t, ('pelvis', -.12), (th, .5), (th, .95), (si, 1.05)); loft(m, R, 6, lw, 'leg.'+side, (True, True), fl)
        strokes(m, R, lw, 6, 'leg.'+side, [[1.1, (6.2, 13.6), (9.4, 11.2)], [(6.1, 14.4), (9.4, 15.2)], [(6.3, 3.0), (9.2, 4.8)], [.9, (8.4, 9.0), (9.6, 10.4)], [.8, (.4, 14.2), (2.0, 13.6)], [.8, (.4, 2.6), (2.0, 3.0)]], sign=1 if fl else -1)
        if not FAST[0]:
            cr_ = np.array([sd*.012, 0, Hh[2]-.03-p['seat']]); Wp = np.eye(NB)[0]; gw = np.zeros((n_, NB))
            for b_, x_ in lw: gw[:, B[b_]] += x_
            for w_, y_, (r_, c_) in ((1.5, -.05, (6.0, 13.4)), (1.1, -.04, (4.6, 14.8)), (1.3, -.03, (6.6, 11.4)), (1.0, -.02, (5.0, 11.8)), (1.2, .05, (6.0, 3.0)), (1.0, .04, (4.4, 2.2)), (1.1, .03, (6.4, 5.0))):
                e_ = bil(R, np.array([r_]), np.array([c_]), True)[0]; u_ = np.linspace(.06, 1, 14)[:, None]; LINES.append(('leg.'+side, 6, (cr_+(0, y_, 0))*(1-u_)+e_*u_, None, .007*w_, Wp*(1-u_)+gw[int(r_)]*u_))
        # boot shaft and foot
        br, ar = p['bootr'], p['anklr']; t = np.array([.18, .5, .72, .9, 1.0]); r = np.array([br*1.08, br, (br+ar)/2, ar, ar*1.02]); cen = Kn+(An-Kn)*t[:, None]
        R = rings(cen, X*sd, Y, np.stack([r, r, np.array([r[0]*1.12, r[1]*1.12, r[2]*1.14, max(ar*1.14, p['heel']*.72), max(ar*1.14, p['heel']*.93)]), r*1.05], 1), .8); loft(m, R, 7 if sd > 0 else 8, mix(t, (si, .86), (ft, 1.0)), 'boot.'+side, (True, True), fl)
        fl_, he, fw, fh, tw = p['footl'], p['heel'], p['footw'], p['footh'], p['toew']; ga = p['ankle']; ya = np.array([he+.003, he, he*.25, -ar*.9, -fl_*.36, -fl_*.5, -fl_*.62, -fl_*.96, -fl_]); top = np.array([fh*.9, fh*1.0, ga+.014, ga+.004, fh*.94, fh*.76, fh*.6, fh*.22, fh*.12]); w2 = np.array([fw*.72, fw*.8, fw*.86, fw*.88, fw*.84, fw*.86, fw*.8, tw+.004, tw*.4])
        cen = np.stack([0*ya+An[0], An[1]+ya, An[2]-ga+top/2], 1); cen[:, 0] += sd*np.interp(ya, [-fl_, 0], [.014, 0]); R = rings(cen, X*sd, Z, np.stack([w2, w2, top/2, top/2], 1), .4); loft(m, R, 7 if sd > 0 else 8, mix(-ya, (ft, fl_*.42), ('toe.'+side, fl_*.6)), 'foot.'+side, (True, True), not fl)
        # heel block
        zh = An[2]-ga; cen = np.array([(An[0], An[1]+he*.45, zh-.012), (An[0], An[1]+he*.45, zh-.011), (An[0], An[1]+he*.45, zh+.03)]); R = rings(cen, X*sd, Y, np.array([[fw*.76, fw*.76, he*.6, he*.6], [fw*.82, fw*.82, he*.64, he*.65], [fw*.8, fw*.8, he*.6, he*.65]]), .4); loft(m, R, 7 if sd > 0 else 8, [(ft, np.ones(3))], 'heel.'+side, (True, True), fl)
    # seat of the trousers
    hz = J['thigh.L'][2]; se = p['seat']; z = np.array([zp+.036, zp+.02, hz-.0, hz-.02-se*.4, hz-.03-se*.72, hz-.036-se]); wx = np.array([ww*.9, ww*.85, .1, .1, .1, .085]); dd = np.array([wd*.95, wd*.98, hd*.92, hd*.84, hd*.66, hd*.42])
    R = rings(np.stack([0*z, 0*z+.004, z], 1), X, Y, np.stack([wx, wx, dd*1.04, dd], 1), .8)[::-1]; dp = np.repeat(np.array([1, .8, .45, 0, 0, 0]), N); xs_ = R.reshape(-1, 3)[:, 0]/.1; tl, tr_ = np.clip(xs_, 0, 1)*.8*dp, np.clip(-xs_, 0, 1)*.8*dp; q_ = np.vstack([tube(6, N), cap(0, N, False), cap(5*N, N, True)]); m.add(R.reshape(-1, 3), q_, 6, [('thigh.L', tl), ('thigh.R', tr_), ('pelvis', 1-tl-tr_)], 'seat')
    # head and neck, in shadow
    Hd = J['head']; r = p['headr']; z = np.array([-.10, -.03, .0, .03, .07, .12, .17, .2, .213]); wx = np.array([.055, .058, .06, .072, .085, .092, .08, .05, .02])*r/.092; f = np.array([.05, .055, .085, .098, .1, .1, .085, .05, .02])*r/.092; bk = np.array([.055, .058, .07, .085, .1, .108, .095, .06, .02])*r/.092
    R = rings(Hd+np.stack([0*z, 0*z-.005, z], 1), X, Y, np.stack([wx, wx, bk, f], 1), .9); R[..., 1] = np.maximum(R[..., 1], Hd[1]+np.interp(R[..., 2]-Hd[2], [p['throatz'], p['browz']], [p['throaty'], p['browy']])+.014+np.maximum(p['throatz']+.03-(R[..., 2]-Hd[2]), 0)*1.1); loft(m, R, 2, mix(z, ('neck', -.08), ('head', .0)), 'head')
    # hair spikes, fanned out of the front of the hood
    root = Hd+np.array([0, p['hairy'], p['hairz']]); q = tube(4, 5); q = np.vstack([q])
    q = tube(5, 5)
    bp = Hd+np.array([0, p['browy'], p['browz']]); tp = Hd+np.array([0, p['throaty'], p['throatz']])
    HS = ((.09, .1, 94, 1.2, .012, -.3), (.11, -.35, 74, .85, .012, -.3), (.13, .3, 59, 1.6, .014, -.25), (.16, -.15, 43, 1.05, .014, -.15), (.19, .4, 29, 1.3, .014, -.05), (.21, -.4, 21, 1.9, .015, .0), (.25, .1, 7, 1.2, .014, .15), (.29, -.1, -8, 1.65, .015, .2), (.33, .35, -20, 1.0, .013, .2), (.35, -.4, -28, 1.35, .014, .2),
          (.4, .1, -42, 1.5, .015, .12), (.45, .55, -50, 1.3, .014, .1), (.47, -.45, -52, 1.6, .014, .1), (.53, .2, -56, 1.75, .015, .1), (.58, -.2, -60, 1.35, .014, .08), (.63, .4, -62, 1.5, .013, .05), (.66, -.5, -64, 1.2, .013, .05), (.24, .95, 24, .8, .012, .1), (.22, -.95, 34, .85, .012, .0))
    for f_, x_, e, l, w, cu in HS:
        aa, ee = np.radians(x_*46), np.radians(e); d = np.array([np.sin(aa)*np.cos(ee), -np.cos(aa)*np.cos(ee), np.sin(ee)]); o = bp+(tp-bp)*f_+np.array([x_*p['hoodo']*np.interp(f_, [0, .25, .6, .9], [.15, .6, .8, .5]), .018-.06*max(np.sin(ee), 0), 0]); L = p['hairl']*l*1.22; u = np.cross(d, Z); u /= np.linalg.norm(u); v = np.cross(u, d); cur = Z*cu*L
        ts = np.array([-.35, .08, .36, .68, 1.0]); rad = w*np.array([1.3, 1.8, .95, .36, .01]); an = np.arange(5)*tau/5
        P = np.stack([o+d*L*tt+cur*max(tt, 0)**2+rr*(np.cos(an)[:, None]*u*1.1+np.sin(an)[:, None]*v*.85) for tt, rr in zip(ts, rad)]).reshape(-1, 3); m.add(P, q, 2, [('head', np.ones(25))], 'hair')
    # cowl: loose cloth over the shoulders
    nt = 28; th = np.arange(nt)*tau/nt; cs, sn = np.cos(th), np.sin(th); cr = p['collarr']; O = J['neck']; zz = np.where(np.arange(nt) % 2, 1, -1); col = p['collar']; fw_ = cs > 0; sw = np.where(fw_, np.abs(sn)**.62, np.abs(sn)**p['cowlp'])
    def ringc(x, f, b, zs, zf, zb_, sn=sn, cs=cs):
        fw_ = cs > 0; sw = np.where(fw_, np.abs(sn)**.62, np.abs(sn)**p['cowlp']); q_ = p['cowlq'] if x > p['shw']+.03 else 1.; return np.stack([x*np.sign(sn)*np.abs(sn)**q_, np.where(fw_, -f, b)*np.abs(cs)**q_, zs*sw+np.where(fw_, zf, zb_)*(1-sw)-(p['cowlv']*np.maximum(cs, 0)**6 if x > p['shw']+.03 else 0)], 1)
    top = p['shz']+p['delt']*1.16+.026; x1 = p['shw']+.03; f1 = p['chestf']*.86+.03; b1 = p['chestb']*.95+.03; x2 = p['shw']+p['delt']*.8+max(p['cowlx'], p['delt']*.45+.03); f2 = p['chestf']+.012+p['cowlf']; b2 = p['chestb']+.012+p['cowlb']; z1f = min(-.03, p['cowlzf']*.45); z1b = p['cowlzb']*.3
    A0 = ringc(cr*.72, cr*.8, cr*.86, col*.5, col*.2-.01, col*.6); A1 = ringc(cr*.92, cr*.98, cr*1.0, .03+col, .0+col*.5, .03+col); A2 = ringc(cr*1.05, cr*1.12, cr*1.05, .02+col*.7, -.005+col*.7, .02+col*.7)
    for A_ in (A0, A1, A2): A_[:, 2] -= .04*np.maximum(cs, 0)**.8
    P1 = ringc(x1, f1, b1, top, z1f, z1b); P2 = ringc(x2, f2, b2, p['shz']+p['cowlzs'], p['cowlzf'], p['cowlzb']); RR = [A0, A1, A2]
    for g_, U, V_, li in ((.5, A2, P1, .3), (1.0, A2, P1, 0), (.55, P1, P2, 1.0), (1.0, P1, P2, 0)):
        r_ = U*(1-g_)+V_*g_; r_[:, 2] += p['cowlup']*li; am = {(.5): .4}.get(g_, 1.0)*(.007 if U is A2 else .008); r_[:, :2] *= (1+zz*am)[:, None]; r_[:, 2] += zz*am*.35; RR.append(r_)
    last = RR[-1].copy(); last[:, :2] *= .94; last[:, 2] += .012; RR.append(last); C_ = np.array(RR)+O; k = len(C_)
    # hood: a pointed gable from the face opening to the peak and down to the nape
    H0 = Hd; by, bz, py, pz, ny, nz, ty, tz = [p[k] for k in ('browy', 'browz', 'peaky', 'peakz', 'napey', 'napez', 'throaty', 'throatz')]; bu = p['bump']
    V = np.array([0, .04, .3, .6, .8, .83, .86, .89, .92, .95, .97, 1.0]); no = p['notch']/.3; th_ = np.radians(32); on_page = lambda r_, d_: (py+r_*np.cos(th_)-d_*np.sin(th_), pz-r_*np.sin(th_)-d_*np.cos(th_)); bk = bu-.05   # he always looks down: the back edge is set as seen from the side with his head bent 32 degrees
    bow_ = lambda f_, u_: tuple(np.array(on_page(0, -u_))+(1-f_)*np.array((by-py, bz-pz))); ridge = np.array([(by, bz), bow_(.05, .002), bow_(.4, .016), bow_(.75, .012), (py, pz), on_page(-.036, .066*no), on_page(-.024, .118*no), on_page(.034+bk, .136*no), on_page(.022+bk, .192*no), on_page(.082+bk, .184*no), on_page(.076+bk, .238*no), on_page(.12+bk, .29*no)])
    gz = np.array([0, .006, .026, .054, .078, .086, .094, .102, .11, .118, .126, .14]); base = np.stack([ty+gz+np.maximum(gz-.085, 0)*(ny-ty)*3, tz-gz*.45], 1)
    hw_ = p['hoodw']; W = np.array([p['hoodo'], p['hoodo']*1.05, hw_, hw_*.95, hw_*.62, hw_*.64, hw_*.73, hw_*.72, hw_*.8, hw_*.79, hw_*.87, p['hoodn']*.85]); T = np.array([0, .14, .34, .56, .78, .93, 1.0]); prof = np.array([.5, .84, 1.0, .86, .48, .14, 0]); nv = len(V)
    t2 = np.concatenate([T, 2-T[-2::-1]]); sg = np.where(t2 <= 1, 1, -1); tt = np.where(t2 <= 1, t2, 2-t2); pr = np.interp(tt, T, prof); G = np.zeros((nv, 13, 3)); pr = np.repeat(pr[None], nv, 0); pr[7:, 5] = pr[7:, 7] = np.array([.42, .3, .42, .32, .3])[:nv-7]
    G[..., 0] = W[:, None]*pr*sg[None]; bow = np.sin(tt*pi)*.012; G[..., 1:] = base[:, None]*(1-tt)[None, :, None]+ridge[:, None]*tt[None, :, None]; G[0, :, 1] += -np.sin(tt*pi)*.0+ (1-tt)*0
    # the lowest edge of the hood lies on the shoulder cloth, from the throat round to the nape; the pleats above it fan out between the two
    aa_ = tt*pi; sA, cA = np.sin(aa_)*sg, np.cos(aa_); U_ = ringc(cr*1.05, cr*1.12, cr*1.05, .02+col*.7, -.005+col*.7, .02+col*.7, sA, cA); V1 = ringc(x1, f1, b1, top, z1f, z1b, sA, cA); V2 = ringc(x2, f2, b2, p['shz']+p['cowlzs'], p['cowlzf'], p['cowlzb'], sA, cA); g_ = np.interp(tt, [0, .2, .5, 1], [0, .22, p['fan'], p['fan']+.75])[:, None]
    E_ = U_+(V1-U_)*np.minimum(g_, 1)+(V2-V1)*np.maximum(g_-1, 0); E_ = E_+np.array([0, 0, .02])+E_*(.05, .05, 0)+O-Hd; E_[:, 2] -= .035*np.maximum(cA, 0)**.8; G[11] = E_
    for k_ in range(5, 11):   # one clean sheet from the peak seam to that edge; the steps live only along its back
        u_ = (k_-4)/7; sh_ = G[4]*(1-u_)+E_*u_; sh_[:, 0] += sg*np.sin(u_*pi)*np.sin(tt*pi)*.012; w_ = sst(.62, 1., tt)[:, None]; rg_ = np.stack([sg*np.interp(tt, [.78, .93, 1], [.05, .024, 0]), 0*tt+ridge[k_, 0]-(1-tt)*.25, 0*tt+ridge[k_, 1]-(1-tt)*.05], 1); G[k_] = sh_*(1-w_)+rg_*w_
    G[:, :, 1] -= (np.sin(tt*pi)*.004)[None]*np.interp(V, [0, .3], [1, 0])[:, None]
    wh = np.interp(tt, [0, .35], [.45, 1])[None]*np.array([1, 1, 1, 1, 1, .857, .714, .571, .429, .286, .143, 0])[:, None]; I = np.concatenate([G[:1]*(.88, 1, 1)+np.stack([0*tt, 0*tt+.012, .02-.05*np.minimum(tt*4, 1)], 1), G[:1]*(.8, 1, 1)+np.stack([0*tt, 0*tt+.06, .03-.08*np.minimum(tt*4, 1)], 1)]); P = np.concatenate([I[::-1], G])+H0; wf = np.concatenate([wh[:1], wh[:1], wh]).ravel()
    m.add(P.reshape(-1, 3), tube(nv+2, 13, False), 1, (hw := [(n_, x_*(1-wf)) for n_, x_ in field(P, p, J)]+[('head', wf)]), 'hood')
    vl = [((G[0, c_]+(0, .012, 0))*(.97, 1, 1), (G[0, c_]+(0, .03, 0))*(0, 1, 1), wf.reshape(nv+2, 13)[2, c_]) for c_ in (5, 4, 3, 2, 1, 0)]+[((G[k_, 0]+(0, .012, .002))*(.97, 1, 1), (G[k_, 0]+(0, .014, .002))*(0, 1, 1), wf.reshape(nv+2, 13)[k_+2, 0]) for k_ in range(1, 12)]
    VP = np.array([(s_*(-1, 1, 1), c_, s_) for s_, c_, _ in vl])+H0; vw = np.repeat([w_ for _, _, w_ in vl], 3); m.add(VP.reshape(-1, 3), np.vstack([tube(len(vl), 3, False), tube(len(vl), 3, False)[:, ::-1]]), 2, [(n_, x_*(1-vw)) for n_, x_ in field(VP, p, J)]+[('head', vw)], 'veil')
    Ls = [[1.1, (4.4, .5), (5.0, 4.4)], [1.2, (6.0, .4), (5.4, 4.7)]]; L2 = [[1.3, (8.0, .3), (7.8, 4.0)], [1.0, (9.3, .3), (9.1, 3.6)], [1.4, (10.6, .3), (10.4, 4.2)], [1.1, (12.2, .3), (12.0, 4.2)]]
    mir = lambda Q_: Q_+[[x if isinstance(x, float) else (x[0], 12-x[1]) for x in l] for l in Q_]; strokes(m, P, hw, 1, 'hood', mir(Ls), wrap=False, sign=-1); strokes(m, P, hw, 1, 'hood', mir(L2), wrap=False, sign=-1)
    s_ = np.array([0, 0, 0, .5, 1., 1.3, 1.6, 1.6]); side = np.abs(sn)**1.5; arm = np.outer(np.interp(s_, [.2, 1, 1.6], [0, .6, .9]), side); wl = (arm*(sn > 0)).ravel(); wr_ = (arm*(sn < 0)).ravel(); nk = np.repeat(np.interp(s_, [0, .5], [.6, 0]), nt)
    cw = [('chest', 1-wl-wr_-nk), ('neck', nk), ('upper.L', wl*.62), ('shoulder.L', wl*.38), ('upper.R', wr_*.62), ('shoulder.R', wr_*.38)]; cw = field(C_, p, J)
    def draped(P_, W_):
        v = P_.reshape(-1, 3)-O; fr = v[:, 1] < 0; ph = np.hypot(v[:, 0]/x2, v[:, 1]/np.where(fr, f2, b2)); sn_ = np.minimum(np.abs(v[:, 0]/x2)/np.maximum(ph, 1e-6), 1); sw_ = sn_**np.where(fr, .62, p['cowlp']); zr = (p['shz']+p['cowlzs'])*sw_+np.where(fr, p['cowlzf'], p['cowlzb'])*(1-sw_)
        c = sst(.5, .95, ph)*np.clip((v[:, 2]-zr+.03)/.04, 0, 1); W_ = W_.copy(); fb = c*(1-sn_)**.7*.95
        for sd_, S_ in ((21, 'upper.L'), (22, 'upper.R')): mv = W_[:, B[S_]]*c; W_[:, sd_] += mv; W_[:, B[S_]] -= mv
        for i_, on_ in ((23, fr), (24, ~fr)):
            for S_ in ('chest', 'neck', 'spine'): mv = W_[:, B[S_]]*fb*on_; W_[:, i_] += mv; W_[:, B[S_]] -= mv
        return W_
    m.add(C_.reshape(-1, 3), tube(k, nt), 1, cw, 'cowl')
    m.w[-1] = draped(C_, m.w[-1]); cw = [(BONES[b_], m.w[-1][:, b_]) for b_ in range(NB) if m.w[-1][:, b_].any()]
    for i, pn in enumerate(m.pn):
        if pn == 'shirt' or pn.startswith('sleeve'): m.w[i] = draped(m.v[i], m.w[i])
    fan = [[1.5, (2.3, .7), (5.6, 6.6)], [1.2, (2.3, .6), (5.6, 5.0)], [1.2, (2.4, .5), (5.6, 3.2)], [1.2, (2.3, .9), (5.4, 8.6)], [1.5, (2.3, -.7), (5.6, -6.6)], [1.2, (2.3, -.6), (5.6, -4.6)], [1.2, (2.4, -.5), (5.6, -2.8)], [1.2, (2.3, -.9), (5.4, -8.6)]]
    strokes(m, C_, cw, 1, 'cowl', fan, sign=-1); k0_ = len(LINES)
    strokes(m, C_, cw, 1, 'cowl', [z for s_ in () for z in ([1.3, (2.3, 1.2*s_), (2.9, 5*s_), (3.0, 8.5*s_)], [1.2, (4.2, 9.4*s_), (3.9, 11*s_), (3.6, 13*s_)], [1.2, (5.4, 9*s_), (5.0, 11*s_), (4.6, 13.2*s_)])], sign=-1); LINES[k0_:] = [(a_, l_+50, *r_) for a_, l_, *r_ in LINES[k0_:]]
    for i, pn in enumerate(m.pn):
        if WHOLE[0] or (pn != 'shirt' and not pn.startswith('sleeve')): continue
        v = m.v[i]-O; ph = np.hypot(v[:, 0]/x2, v[:, 1]/np.where(v[:, 1] < 0, f2, b2)); sn_ = np.abs(v[:, 0]/x2)/np.maximum(ph, 1e-6); sw_ = np.minimum(sn_, 1)**np.where(v[:, 1] < 0, .62, p['cowlp']); zr = (p['shz']+p['cowlzs'])*sw_+np.where(v[:, 1] < 0, p['cowlzf'], p['cowlzb'])*(1-sw_); hid = v[:, 2] > zr+.05
        q = m.f[i]; keep = ~hid[q-q.min()].all(1); m.f[i] = q[keep]; m.lab[i] = m.lab[i][keep]
    m.part = sum(([pn]*len(q) for pn, q in zip(m.pn, m.f)), [])
    Vv = np.vstack(m.v); Q = np.vstack(m.f); lab = np.concatenate(m.lab); W_ = np.vstack(m.w)
    return Vv, Q, lab, W_, j, m.part
if __name__ == '__main__':
    v, q, l, w, j, part = build(S0); print(len(v), 'points', len(q), 'quads', v.min(0), v.max(0))

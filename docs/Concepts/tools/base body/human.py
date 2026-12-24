"""A real human body with sliders, on the same poses as before. z up, faces -y, his left is +x, metres."""
import os, sys; os.environ.setdefault('OMP_NUM_THREADS', '1'); os.environ.setdefault('OPENBLAS_NUM_THREADS', '1'); os.environ.setdefault('NUMBA_NUM_THREADS', '1')
import numpy as np, cv2; HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
D = np.load(HERE+'/data.npz'); V0, F, NV = D['V'], D['F'].astype(np.int32), int(D['nb']); TN = [str(x) for x in D['names']]; TT = D['T'].reshape(len(TN), 2, -1); MAC = D['mac'].reshape(3, 3, -1); MB = [str(b) for b in D['bones']]; HJ = D['H']; TJ = D['Tl']
BONES = ['pelvis', 'spine', 'spine2', 'chest', 'chest2', 'neck', 'neck2', 'head']; PARENT = [-1, 0, 1, 2, 3, 4, 5, 6]
for s in 'LR':
    k = len(BONES); BONES += [f'{b}.{s}' for b in ('shoulder', 'upper', 'upper2', 'fore', 'fore2', 'hand')]; PARENT += [4, k, k+1, k+2, k+3, k+4]
    for f in range(1, 6):
        for j in range(1, 4): BONES.append(f'finger{f}-{j}.{s}'); PARENT.append(k+5 if j == 1 else len(BONES)-2)
    k = len(BONES); BONES += [f'{b}.{s}' for b in ('thigh', 'thigh2', 'knee', 'shin', 'foot', 'toe')]; PARENT += [0, k, k+1, k+2, k+3, k+4]
B = {b: i for i, b in enumerate(BONES)}; NB = len(BONES)
def to(m):
    s = m[-1] if m[-2:] in ('.L', '.R') else ''; n = m[:-2] if s else m
    for a, b in (('root', 'pelvis'), ('spine05', 'pelvis'), ('spine04', 'spine'), ('spine03', 'spine2'), ('spine02', 'chest'), ('spine01', 'chest2'), ('breast', 'chest'), ('neck01', 'neck'), ('neck02', 'neck2'), ('neck03', 'neck2'), ('pelvis', 'pelvis')):
        if n == a: return B[b]
    for a, b in (('clavicle', 'shoulder'), ('shoulder01', 'shoulder'), ('upperarm01', 'upper'), ('upperarm02', 'upper2'), ('lowerarm01', 'fore'), ('lowerarm02', 'fore2'), ('wrist', 'hand'), ('metacarpal', 'hand'), ('finger', None), ('upperleg01', 'thigh'), ('upperleg02', 'thigh2'), ('lowerleg', 'shin'), ('foot', 'foot'), ('toe', 'toe')):
        if n.startswith(a): return B[(b or n)+'.'+s]
    return B['head']
WT = np.zeros((NV, NB), np.float32)
for i, m in enumerate(MB): WT[:, to(m)] += D['W'][:, i]
# the ribs bend as one soft curve from the bottom of the chest to the collarbones; each knee gets a helper bone that takes half the bend
_c, _d = B['chest'], B['chest2']; _t = np.clip((V0[:NV, 2]-.335)/(.575-.335), 0, 1); _t = _t*_t*(3-2*_t); _m = WT[:, _c]+WT[:, _d]; WT[:, _c], WT[:, _d] = _m*(1-_t), _m*_t
for S in 'LR': _a, _b, _k = B['thigh2.'+S], B['shin.'+S], B['knee.'+S]; _m = np.minimum(WT[:, _a], WT[:, _b]); WT[:, _k] += 1.6*_m; WT[:, _a] -= .8*_m; WT[:, _b] -= .8*_m
# softer weights everywhere but the head, hands and toes: no hard folds at the armpit, neck base, hip and knee
_e = np.unique(np.sort(np.vstack([F[:, [0, 1]], F[:, [1, 2]], F[:, [2, 3]], F[:, [3, 0]]]), 1), axis=0); _e = _e[_e[:, 0] != _e[:, 1]]; _dg = np.bincount(_e.ravel(), minlength=NV)[:, None]; _keep = np.clip(1.6*WT[:, [i for b, i in B.items() if b.split('.')[0] in ('head', 'hand', 'toe') or b.startswith('finger')]].sum(1), 0, 1)[:, None]
_sf = np.array([dict(upper=.35, upper2=.3, fore=.3, fore2=.3, shoulder=.7).get(b.split('.')[0], 1.) for b in BONES]); _sf = (WT@_sf)[:, None]
for _ in range(14): _s = np.zeros_like(WT); np.add.at(_s, _e[:, 0], WT[_e[:, 1]]); np.add.at(_s, _e[:, 1], WT[_e[:, 0]]); WT = WT+(1-_keep)*.6*_sf*(_s/_dg-WT)
WT = np.where(WT < .004, 0, WT); WT = (WT/WT.sum(1, keepdims=True)).astype(np.float32)
if os.path.exists(HERE+'/weights.npz'): WT = np.load(HERE+'/weights.npz')['w']   # baked by bake.py
SRC = dict(pelvis='spine05', spine='spine04', spine2='spine03', chest='spine02', chest2='spine01', neck='neck01', neck2='neck02', head='head', shoulder='clavicle', upper='upperarm01', upper2='upperarm02', fore='lowerarm01', fore2='lowerarm02', hand='wrist', thigh='upperleg01', thigh2='upperleg02', knee='lowerleg01', shin='lowerleg01', foot='foot', toe='toe2-1')
def src(b): n, s = (b[:-2], b[-2:]) if b[-2:] in ('.L', '.R') else (b, ''); return MB.index(SRC.get(n, n)+s)
HM = HJ[[src(b) for b in BONES]]
# ---- shape: every slider goes from -1 (less) to 1 (more)
SHAPE = {n: (0., -1., 1.) for n in TN}; SHAPE.update({'foot-scale-horiz': (.2, .1, .5), 'foot-scale': (-.3, -1., -.1), 'foot-scale-depth': (.2, 0., .5), 'leg-valgus': (0., -.1, .1), 'lowerleg-height': (-.6, -1.2, -.4), 'stomach-tone': (.8, .6, 1.), 'lowerleg-scale-depth': (0., -1., .35), 'lowerleg-muscle': (0., -1., .3), 'lowerleg-scale-horiz': (0., -1., .35), 'wrist-circ': (.95, .7, 1.2), 'head-scale-horiz': (-.3, -.5, .1), 'head-scale-vert': (-.4, -.6, .2), 'head-scale-depth': (-.1, -1., .2), 'neck-height': (-.4, -1., 0.), 'neck-scale-vert': (-.4, -1., .0), 'hand-scale': (.3, .1, .5), 'hand-fingers-diameter': (.4, .2, .7), 'trapezius': (.8, .5, 1.4), 'lower-thigh': (.9, .7, 1.2), 'elbow': (.7, .6, .9), 'kneecap': (1.25, .9, 1.5), 'hand-fingers-length': (-.4, -.8, -.1), 'forearm-shape': (.95, .8, 1.15), 'upperleg-scale-depth': (.1, 0., .3), 'upperleg-scale-horiz': (-.2, -.35, 0.), 'thigh-circ': (0., -.1, .3), 'ankle-circ': (.2, 0., .6), 'upperarm-shoulder-muscle': (.4, .1, .6), 'hips-circ': (-.5, -.9, 0.), 'buttocks-volume': (-.1, -.3, .5), 'lowerarm-muscle': (.5, -.5, .8), 'torso-scale-depth': (.1, -.5, .25), 'bust-circ': (0., -1., .3), 'waist-circ': (.5, .4, 1.), 'upper-back': (.9, .5, 1.4), 'hand-fingers-distance': (-1.1, -1.4, -.9), 'torso-muscle-pectoral': (-.15, -.35, .2), 'hip-scale-horiz': (0., -.4, 1.), 'hip-scale-depth': (0., -.35, 1.), 'napetowaist-dist': (-.2, -.65, 1.), 'upperleg-muscle': (.2, .1, .5), 'upperarm-scale-horiz': (0., -.25, 1.), 'neck-circ': (0., -.2, 1.), 'lowerarm-scale-depth': (0., -1., .4)}); SHAPE.update(muscle=(1.2, 1.1, 1.4), weight=(.45, .2, .6), size=(1.05, .9, 1.25))
for _k, _r in {'upperarm-length': (-1.6, 1.), 'lowerarm-length': (-2.2, 1.), 'lowerleg-height': (-1.6, .4), 'lowerleg-muscle': (-1., .8), 'lowerleg-scale-horiz': (-1., .8), 'lowerleg-scale-depth': (-1., .6), 'ankle-circ': (0., 1.2), 'foot-scale': (-1., .3), 'neck-height': (-1.4, 0.), 'neck-circ': (-.2, 1.4), 'hand-scale': (.1, .8)}.items(): SHAPE[_k] = (SHAPE[_k][0], *_r)
SN = list(SHAPE); S0, SLO, SHI = [np.array([SHAPE[k][i] for k in SN]) for i in range(3)]; NT = len(TN)
_T = np.concatenate([TT[:, 0], TT[:, 1]]).astype(np.float32)
# calm the chest surface: a mannequin needs no small dense detail there, and it pinches into points when he hunches
import scipy.sparse as _sp
_A = _sp.coo_matrix((np.ones(len(_e)*2, np.float32), (np.r_[_e[:, 0], _e[:, 1]], np.r_[_e[:, 1], _e[:, 0]])), (NV, NV)).tocsr(); _L = _sp.diags(1/np.asarray(_A.sum(1)).ravel().astype(np.float32))@_A
_st = lambda x, a, b: np.clip((x-a)/(b-a), 0, 1)**2*(3-2*np.clip((x-a)/(b-a), 0, 1)); _v = V0[:NV]; _mk = _st(_v[:, 2], .37, .44)*_st(-_v[:, 2], -.60, -.54)*_st(-np.abs(_v[:, 0]), -.20, -.15)*_st(-_v[:, 1], .02, .06)*(WT[:, [i for b, i in B.items() if b[:5] in ('upper', 'fore.', 'fore2')]].sum(1) < .5)
_S = _sp.identity(NV, np.float32, format='csr')+_sp.diags(.6*_mk.astype(np.float32))@(_L-_sp.identity(NV, np.float32, format='csr')); CI = np.flatnonzero(_mk > .001); _R = _sp.identity(NV, np.float32, format='csr')[CI]
for _ in range(7): _R = _R@_S
_R = _R.tocsr()
def build(s):
    a = np.concatenate([np.maximum(-s[:NT], 0), np.maximum(s[:NT], 0)]).astype(np.float32); m, w, size = s[NT:]
    f = lambda x: np.array([max(1-2*x, 0), 2*x if x < .5 else 2-2*x, max(2*x-1, 0)], np.float32); mw = np.outer(f(m), f(w)).ravel()
    P = (V0+(a@_T+mw@MAC.reshape(9, -1)).reshape(-1, 3))*np.float32(size); j = (HM@P).astype(float); v = P[:NV]; v[CI] = _R@v; dz = v[:, 2].min(); v = v-np.array([0, 0, dz], np.float32); j[:, 2] -= dz; return v, j
# ---- pose
import ras; from ras import rot, axis
POSE = {k: v for k, v in ras.POSE.items() if k[:2] not in ('cd', 'cf')}; POSE.update(gripL=(94, 25, 104), gripR=(94, 25, 104)); POSE.update(pitch=(22, 8, 34), hdf=(8, -18, 45), chf=(18, -5, 46), spf=(12, -10, 38), lean=(18, 0, 75)); [POSE.update({'hab'+s_: (0, -14, 14), 'haf'+s_: (0, -10, 14), 'ans'+s_: (0, -18, 18), 'ant'+s_: (0, -16, 16), 'toe'+s_: (0, -6, 55)}) for s_ in 'LR']; PN = list(POSE); Q0, QLO, QHI = [np.array([POSE[k][i] for k in PN], float) for i in range(3)]; PI = {k: i for i, k in enumerate(PN)}
X, Y, Z = np.eye(3)
def unit(v): return v/np.linalg.norm(v)
THUMB = np.load(HERE+'/thumb.npy') if os.path.exists(HERE+'/thumb.npy') else np.zeros((3, 3))
def pose_mats(q, j):
    d = {k: np.radians(q[i]) for k, i in PI.items()}; R = np.repeat(np.eye(3)[None], NB, 0)
    R[0] = rot(2, d['turn'])@rot(1, d['tilt'])@rot(0, d['lean']); R[7] = rot(0, d['hdf'])@rot(1, d['hds'])@rot(2, d['hdt'])
    for i_, k_, w_ in ((1, 'sp', .5), (2, 'sp', .5), (3, 'ch', .45), (4, 'ch', .55), (5, 'nk', .5), (6, 'nk', .5)): R[i_] = rot(0, d[k_+'f']*w_)@rot(1, d[k_+'s']*w_)@rot(2, d[k_+'t']*w_)
    for s, S in ((1, 'L'), (-1, 'R')):
        o = B['shoulder.'+S]; a = unit(j[o+3]-j[o+1]); a2 = unit(j[o+5]-j[o+3]); fl = unit(np.cross(a, -Y)); t = B['thigh.'+S]
        R[o] = rot(1, -s*d['clu'+S])@rot(2, -s*d['clf'+S]); R[o+1] = rot(0, -d['upf'+S])@rot(1, -s*d['ups'+S])@axis(a, s*d['upt'+S]*.45); R[o+2] = axis(a, s*d['upt'+S]*.55)
        R[o+3] = axis(fl, d['elb'+S])@axis(a2, s*d['fot'+S]*.4); R[o+4] = axis(a2, s*d['fot'+S]*.6); R[o+5] = axis(unit(Y-a2*(Y@a2)), s*d['haf'+S])@axis(fl, d['hab'+S])
        h = o+5; n = unit(np.cross(j[h+4]-j[h], j[h+13]-j[h]))*s   # out of the back of the hand
        for f in range(5):
            for k in range(3):
                b = h+1+3*f+k; c = j[b+1]-j[b] if k < 2 else j[b]-j[b-1]; g = np.radians(q[PI['grip'+S]])
                if f: R[b] = axis(unit(np.cross(n, c))*-1, g*(.95, 1.12, .9)[k])
                else: r_ = THUMB[k]*(1, s, s)*g/np.radians(100); a_ = np.linalg.norm(r_); R[b] = axis(r_/a_, a_) if a_ > 1e-6 else np.eye(3)
        R[t] = rot(0, -d['thf'+S])@rot(1, -s*d['ths'+S])@rot(2, s*d['tht'+S]*.45); R[t+1] = rot(2, s*d['tht'+S]*.55); R[t+2] = R[t+3] = rot(0, d['kne'+S]*.5); R[t+4] = rot(0, -d['anf'+S])@rot(1, s*d['ans'+S])@rot(2, s*d['ant'+S]); R[t+5] = rot(0, -d['toe'+S])
    G = np.zeros((NB, 3, 3)); pos = np.zeros((NB, 3))
    for i, pa in enumerate(PARENT):
        if pa < 0: G[i] = R[i]; pos[i] = j[i]
        else: G[i] = G[pa]@R[i]; pos[i] = pos[pa]+G[pa]@(j[i]-j[pa])
    return G, pos
def skin(v, j, q, W=None):
    W = WT if W is None else W; G, pos = pose_mats(q, j); A = np.concatenate([G, (pos-np.einsum('bij,bj->bi', G, j))[:, :, None]], 2).astype(np.float32); M = (W@A.reshape(NB, 12)).reshape(-1, 3, 4); return np.einsum('nij,nj->ni', M[:, :, :3], v)+M[:, :, 3], pos, G
def view(P, q, org): return ras.view(P, np.concatenate([q[:3], np.zeros(80)]), org)
def shade(P, W, H, cam, k=.0, ss=2, tint=None):
    """plain clay render, P in camera space"""
    f = 1/(1-P[:, 2:3]*k); S = np.concatenate([P[:, :2]*f*cam[0]*ss+np.array(cam[1:3])*ss, P[:, 2:3]*cam[0]], 1).astype(np.float32); T = np.vstack([F[:, [0, 1, 2]], F[:, [0, 2, 3]]]); ix, zb = ras.raster(S, T, W*ss, H*ss)
    n = np.zeros_like(P); fn = np.cross(P[F[:, 2]]-P[F[:, 0]], P[F[:, 3]]-P[F[:, 1]]); [np.add.at(n, F[:, i], fn) for i in range(4)]; n /= np.linalg.norm(n, axis=1, keepdims=True)+1e-9
    tr = T[np.maximum(ix, 0)]; A, B_, C = [S[tr[..., i]] for i in range(3)]; yy, xx = np.mgrid[0:H*ss, 0:W*ss]+.5; ar = (B_[..., 0]-A[..., 0])*(C[..., 1]-A[..., 1])-(B_[..., 1]-A[..., 1])*(C[..., 0]-A[..., 0])+1e-9
    u = ((B_[..., 0]-xx)*(C[..., 1]-yy)-(B_[..., 1]-yy)*(C[..., 0]-xx))/ar; w = ((C[..., 0]-xx)*(A[..., 1]-yy)-(C[..., 1]-yy)*(A[..., 0]-xx))/ar; N = u[..., None]*n[tr[..., 0]]+w[..., None]*n[tr[..., 1]]+(1-u-w)[..., None]*n[tr[..., 2]]; N /= np.linalg.norm(N, axis=2, keepdims=True)+1e-9; N *= np.sign(np.median(N[..., 2][ix >= 0]))
    l = N@unit(np.array([-.5, -.6, .62])); r = N@unit(np.array([.8, -.1, .3])); g = 74+132*np.clip(l, 0, 1)+34*np.clip(r, 0, 1); col = np.repeat(g[..., None], 3, 2)
    if tint is not None: ti = u*tint[tr[..., 0]]+w*tint[tr[..., 1]]+(1-u-w)*tint[tr[..., 2]]; col = col*np.where(ti > 0, .3, 1)[..., None]
    z = np.where(ix >= 0, zb, -1e4); e = np.zeros(ix.shape, bool); e[:-1] |= np.abs(np.diff(z, axis=0)) > 9*ss; e[:, :-1] |= np.abs(np.diff(z, axis=1)) > 9*ss; e = cv2.dilate(e.astype(np.uint8), np.ones((3, 3), np.uint8)) > 0
    out = np.where((ix >= 0)[..., None], col, 226); out[e] = 20; return cv2.resize(out.clip(0, 255).astype(np.uint8), (W, H), interpolation=cv2.INTER_AREA), ix[ss//2::ss, ss//2::ss]
if __name__ == '__main__':
    v, j = build(S0); print('height', np.ptp(v[:, 2])); rows = []
    for grip in (0, 1):
        q = Q0*0
        if grip: q[[PI['gripL'], PI['gripR']]] = 85; q[[PI['elbL'], PI['elbR']]] = 60; q[[PI['kneL'], PI['kneR']]] = 50; q[[PI['thfL'], PI['thfR']]] = 45
        r = []
        for yaw in (0, 45, 90, 180): q[0] = yaw; P, pos, G = skin(v, j, q); r.append(shade(view(P, q, pos[0]), 480, 760, (370, 240, 390))[0])
        rows.append(np.hstack(r))
    q[0] = 40; P, pos, G = skin(v, j, q); h = [shade(view(P, q, pos[B['hand.'+s]]), 480, 400, (1500, 240, 160))[0] for s in 'LR']; q[0] = -40; P, pos, G = skin(v, j, q); h += [shade(view(P, q, pos[B['hand.'+s]]), 480, 400, (1500, 240, 160))[0] for s in 'LR']; rows.append(np.hstack(h)); cv2.imwrite('view.png', np.vstack(rows))

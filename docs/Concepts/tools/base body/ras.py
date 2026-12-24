import numpy as np, numba as nb, cv2
from body import *
def tris(q): return np.vstack([q[:, [0, 1, 2]], q[:, [0, 2, 3]]]).astype(np.int32)
@nb.njit(cache=True, fastmath=True)
def raster(P, T, W, H):
    """P (n,3) screen x, y, depth (bigger is nearer). Returns triangle index and depth per pixel."""
    ix = np.full((H, W), -1, np.int32); zb = np.full((H, W), -1e9, np.float32)
    for t in range(len(T)):
        a, b, c = T[t]; ax, ay, az = P[a]; bx, by, bz = P[b]; cx, cy, cz = P[c]; ar = (bx-ax)*(cy-ay)-(by-ay)*(cx-ax)
        if abs(ar) < 1e-9: continue
        x0 = max(0, int(np.floor(min(ax, bx, cx)))); x1 = min(W-1, int(np.ceil(max(ax, bx, cx)))); y0 = max(0, int(np.floor(min(ay, by, cy)))); y1 = min(H-1, int(np.ceil(max(ay, by, cy))))
        ia = 1./ar
        for y in range(y0, y1+1):
            py = y+.5
            for x in range(x0, x1+1):
                px = x+.5; u = ((bx-px)*(cy-py)-(by-py)*(cx-px))*ia
                if u < 0: continue
                v = ((cx-px)*(ay-py)-(cy-py)*(ax-px))*ia
                if v < 0 or u+v > 1: continue
                z = u*az+v*bz+(1-u-v)*cz
                if z > zb[y, x]: zb[y, x] = z; ix[y, x] = t
    return ix, zb
def rot(ax, a):
    c, s = np.cos(a), np.sin(a); R = np.eye(3); i, j = [(1, 2), (2, 0), (0, 1)][ax]; R[i, i] = c; R[j, j] = c; R[i, j] = -s; R[j, i] = s; return R
def axis(u, a):
    u = np.asarray(u, float)/np.linalg.norm(u); K = np.array([[0, -u[2], u[1]], [u[2], 0, -u[0]], [-u[1], u[0], 0]]); return np.eye(3)+np.sin(a)*K+(1-np.cos(a))*K@K
# pose numbers (degrees), name: (start, low, high)
POSE = dict(yaw=(0,-200,200), pitch=(18,0,50), roll=(0,-15,15), lean=(15,-10,75), tilt=(0,-30,30), turn=(0,-35,35),
 spf=(10,-20,45), sps=(0,-25,25), spt=(0,-30,30), chf=(10,-20,40), chs=(0,-20,20), cht=(0,-30,30), nkf=(10,-30,55), nks=(0,-30,30), nkt=(0,-45,45), hdf=(5,-35,45), hds=(0,-25,25), hdt=(0,-50,50))
for s_ in 'LR': POSE.update({'clu'+s_:(0,-15,16), 'clf'+s_:(0,-25,30), 'upf'+s_:(0,-80,110), 'ups'+s_:(-15,-45,110), 'upt'+s_:(0,-90,90), 'elb'+s_:(20,0,140), 'fot'+s_:(0,-80,80), 'hab'+s_:(0,-45,45), 'haf'+s_:(0,-40,50),
 'thf'+s_:(30,-45,125), 'ths'+s_:(10,-25,65), 'tht'+s_:(0,-45,72), 'kne'+s_:(40,0,140), 'anf'+s_:(0,-50,45), 'ans'+s_:(0,-42,42), 'ant'+s_:(0,-30,30), 'toe'+s_:(0,-10,85)})
POSE.update(cdL=(0,-16,20), cfL=(0,-14,14), cdR=(0,-16,20), cfR=(0,-14,14), cfF=(0,-16,24), cfB=(0,-24,18))   # shoulder cloth: raise and swing each corner, lift the front and the back hem
PN = list(POSE); Q0 = np.array([POSE[k][0] for k in PN], float); QLO = np.array([POSE[k][1] for k in PN], float); QHI = np.array([POSE[k][2] for k in PN], float); PI = {k: i for i, k in enumerate(PN)}
def pose_mats(q, j):
    d = {k: np.radians(q[i]) for k, i in PI.items()}; R = [np.eye(3)]*NB
    R[0] = rot(2, d['turn'])@rot(1, d['tilt'])@rot(0, d['lean'])
    R[1] = rot(0, d['spf'])@rot(1, d['sps'])@rot(2, d['spt']); R[2] = rot(0, d['chf'])@rot(1, d['chs'])@rot(2, d['cht']); R[3] = rot(0, d['nkf'])@rot(1, d['nks'])@rot(2, d['nkt']); R[4] = rot(0, d['hdf'])@rot(1, d['hds'])@rot(2, d['hdt'])
    for o, t, s, S in ((5, 13, 1, 'L'), (9, 16, -1, 'R')):
        a = ARM*(s, 1, 1); inner = np.cross(a, Y)*s; fl = np.cross(a, -Y)   # turning about fl brings the arm forward
        R[o] = rot(1, -s*d['clu'+S])@rot(2, -s*d['clf'+S]); R[o+1] = rot(0, -d['upf'+S])@rot(1, -s*d['ups'+S])@axis(a, s*d['upt'+S]); R[o+2] = axis(fl, d['elb'+S])@axis(a, s*d['fot'+S]); R[o+3] = axis(Y, s*d['haf'+S])@axis(fl, d['hab'+S])
        R[t] = rot(0, -d['thf'+S])@rot(1, -s*d['ths'+S])@rot(2, s*d['tht'+S]); R[t+1] = rot(0, d['kne'+S]); R[t+2] = rot(0, -d['anf'+S])@rot(1, s*d['ans'+S])@rot(2, s*d['ant'+S]); R[19 if s > 0 else 20] = rot(0, -d['toe'+S])
        R[21 if s > 0 else 22] = rot(1, -s*d['cd'+S])@rot(0, d['cf'+S])
    R[23] = rot(0, -d['cfF']); R[24] = rot(0, -d['cfB'])
    G = np.zeros((NB, 3, 3)); pos = np.zeros((NB, 3))
    for i, pa in enumerate(PARENT):
        if pa < 0: G[i] = R[i]; pos[i] = j[i]
        else: G[i] = G[pa]@R[i]; pos[i] = pos[pa]+G[pa]@(j[i]-j[pa])
    return G, pos
def skin(V, Wt, j, q):
    G, pos = pose_mats(q, j); A = np.zeros((NB, 3, 4)); A[:, :, :3] = G; A[:, :, 3] = pos-np.einsum('bij,bj->bi', G, j)
    M_ = (Wt@A.reshape(NB, 12)).reshape(-1, 3, 4); return np.einsum('nij,nj->ni', M_[:, :, :3], V)+M_[:, :, 3], pos, G
def view(P, q, org):
    """camera space: x right, y down, z towards the viewer, in body units"""
    R = rot(1, np.radians(q[PI['roll']]))@rot(0, np.radians(q[PI['pitch']]))@rot(2, np.radians(q[PI['yaw']])); c = (P-org)@R.T; return np.stack([c[:, 0], -c[:, 2], -c[:, 1]], 1)
def persp(c, k): return c[:, :2]*(1/(1-c[:, 2:3]*k))
def place(c, k, W, H, fit=None, cam=None):
    xy = persp(c, k)
    if cam is None: lo, hi = xy.min(0), xy.max(0); s = min(W*.9/(hi[0]-lo[0]), H*.92/(hi[1]-lo[1])); t = np.array([W, H])/2-s*(lo+hi)/2
    else: s, t = cam
    return np.concatenate([xy*s+t, c[:, 2:3]], 1).astype(np.float32), s, t
PAGE = 226
TH = {6: (.02, -.42), 1: (.62, -.02)}
TONE = {1:(96,118,142), 2:(5,5,7), 3:(4,5,8), 4:(150,206,246), 5:(150,206,246), 6:(150,186,208), 7:(4,5,8), 8:(4,5,8), 9:(2,2,4)}
def ink(P, Q, lab, part, W, H, ss=2, light=(-.45,-.65,.6), wob=.55, line=2.2, seed=1):
    """P on screen for a W x H page. Flat ink tones with rough black lines."""
    Ps = P.astype(np.float32).copy(); Ps[:, :2] *= ss; m = len(Q); st = lab > 10; Tb = tris(Q[~st]); mb = (~st).sum(); ib, zb = raster(Ps, Tb, W*ss, H*ss); ids = np.flatnonzero(~st); T = tris(Q); ix = np.where(ib >= 0, ids[np.maximum(ib, 0) % mb]+(np.maximum(ib, 0)//mb)*m, -1); Ts = tris(Q[st]); is_, zs = raster(Ps, Ts, W*ss, H*ss) if st.any() else (np.full_like(ib, -1), zb); sid = np.flatnonzero(st); sl = np.where(is_ >= 0, lab[sid[np.maximum(is_, 0) % max(st.sum(), 1)]]-10, -1) if st.any() else is_; STR = (is_ >= 0) & (ib >= 0) & (zs > zb) & (sl == np.where(ib >= 0, lab[ids[np.maximum(ib, 0) % mb]], -2)); qd = np.where(ix >= 0, ix % m, -1)
    scale = np.median(np.abs(P[:, 0]-P[:, 0].mean()))
    V = P.copy().astype(float); V[:, 2] *= SCALE[0]; fn = np.cross(V[Q[:, 2]]-V[Q[:, 0]], V[Q[:, 3]]-V[Q[:, 1]]); vn = np.zeros_like(V); [np.add.at(vn, Q[:, k], fn) for k in range(4)]
    vn /= np.linalg.norm(vn, axis=1, keepdims=True)+1e-9; fnn = fn/(np.linalg.norm(fn, axis=1, keepdims=True)+1e-9)
    tr = T[np.maximum(ix, 0)]; h, w = ix.shape; yy, xx = np.mgrid[0:h, 0:w]+.5; A, B_, C_ = [Ps[tr[..., k]] for k in range(3)]; ar = (B_[..., 0]-A[..., 0])*(C_[..., 1]-A[..., 1])-(B_[..., 1]-A[..., 1])*(C_[..., 0]-A[..., 0])+1e-9
    u = ((B_[..., 0]-xx)*(C_[..., 1]-yy)-(B_[..., 1]-yy)*(C_[..., 0]-xx))/ar; v = ((C_[..., 0]-xx)*(A[..., 1]-yy)-(C_[..., 1]-yy)*(A[..., 0]-xx))/ar
    n = u[..., None]*vn[tr[..., 0]]+v[..., None]*vn[tr[..., 1]]+(1-u-v)[..., None]*vn[tr[..., 2]]; n = n*.45+fnn[np.maximum(qd, 0)]*.55; n /= np.linalg.norm(n, axis=2, keepdims=True)+1e-9; back = n[..., 2] < 0; n = np.where(back[..., None], -n, n); n[qd < 0] = (0, 0, 1)
    lx = np.array(light)/np.linalg.norm(light); s = n@lx; L0 = np.where(qd >= 0, lab[np.maximum(qd, 0)], 0); L = L0 % 10; ST = STR; g0 = None; g = np.full((h, w), float(PAGE)); s = cv2.GaussianBlur(s.astype(np.float32), (0, 0), 1.2*ss)
    for k, (lo, mid, hi) in TONE.items(): g = np.where(L == k, np.where(s > TH.get(k, (.5, .05))[0], hi, np.where(s > TH.get(k, (.5, .05))[1], mid, lo)), g)
    g = np.where((L == 1) & back, 40, g)
    pid = {k: i for i, k in enumerate(dict.fromkeys(part))}; par = np.array([pid[k] for k in part]); pm = np.where(qd >= 0, par[np.maximum(qd, 0)], -1); z = np.where(qd >= 0, zb*SCALE[0], -1e4)
    e = np.zeros((h, w), bool); f = np.zeros((h, w), bool)
    for dy, dx in ((0, 1), (1, 0)):
        a = (slice(0, h-dy), slice(0, w-dx)); b = (slice(dy, h), slice(dx, w)); same = L[a] == L[b]; dz = np.abs(z[a]-z[b]); q1 = (L[a] != L[b]) | (dz > 16*ss*(PX[0]/600)); leg = L[a] == 6; q2 = ((pm[a] != pm[b]) & (dz > np.where(leg, 20, 7)*ss*(PX[0]/600))) | (((n[a]*n[b]).sum(-1) < .62) & (~leg | (pm[a] == pm[b]))); e[a] |= q1; f[a] |= q2 & ~q1 & ~ST[a] & ~ST[b]
    def thick(mask, r): return cv2.dilate(mask.astype(np.uint8), cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (r, r)))
    g = np.where(ST, 8, g); li = np.maximum(thick(e, max(2, int(line*ss*1.5)))*1., thick(f, max(1, int(line*ss*.7)))*.85); rng = np.random.default_rng(seed); nx, ny = [cv2.resize(rng.normal(size=(h//(26*ss)+2, w//(26*ss)+2)).astype(np.float32), (w, h), interpolation=cv2.INTER_CUBIC)*wob*ss for _ in range(2)]
    g = g*(1-li)+6*li; g = cv2.remap(g.astype(np.float32), (xx-.5).astype(np.float32)+nx, (yy-.5).astype(np.float32)+ny, cv2.INTER_LINEAR, borderValue=PAGE)
    return cv2.resize(g, (W, H), interpolation=cv2.INTER_AREA).clip(0, 255).astype(np.uint8), L[ss//2::ss, ss//2::ss]
SCALE = [1.]; PX = [600.]
def shot(s, q, W, H, cam=None, k=.12, wire=None, **kw):
    V, Q, lab, Wt, j, part = build(s); P, pos, _ = skin(V, Wt, j, q); c = view(P, q, pos[0]); S, sc, t = place(c, k, W, H, cam=cam); SCALE[0] = sc; PX[0] = sc; return ink(S, Q, lab, part, W, H, **kw)
if __name__ == '__main__':
    import sys
    rows = []
    for yaw in (0, 35, 90, 145, 180):
        q = Q0*0; q[PI['yaw']] = yaw; q[PI['pitch']] = 8; rows.append(shot(S0, q, 620, 820)[0])
    cv2.imwrite('turn.png', np.hstack(rows))

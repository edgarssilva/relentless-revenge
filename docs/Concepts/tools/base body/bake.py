"""bake.py fits... : bend the body in many poses, relax the creases while keeping every rest detail (delta mush), then solve plain bone weights that do the same. Writes wt.npy"""
import sys, os
if os.path.exists('wt.npy'): os.remove('wt.npy')
from hfit import *; import scipy.sparse as sp, time
t0 = time.time(); NEI = np.unique(np.sort(np.vstack([F[:, [0, 1]], F[:, [1, 2]], F[:, [2, 3]], F[:, [3, 0]]]), 1), axis=0); NEI = NEI[NEI[:, 0] != NEI[:, 1]]; A_ = sp.coo_matrix((np.ones(len(NEI)*2), (np.r_[NEI[:, 0], NEI[:, 1]], np.r_[NEI[:, 1], NEI[:, 0]])), (NV, NV)).tocsr(); L_ = sp.diags(1/np.asarray(A_.sum(1)).ravel())@A_
soft = np.array([1. if b.split('.')[0] in ('pelvis', 'spine', 'spine2', 'chest', 'chest2', 'neck', 'neck2', 'shoulder', 'thigh', 'thigh2', 'knee', 'shin') else .55 if b.split('.')[0] in ('upper', 'upper2', 'fore') else 0. for b in BONES]); sf = (WT@soft)[:, None]
def relax(P, n=30):
    for _ in range(n): P = P+sf*.55*(L_@P-P)
    return P
T3 = np.vstack([F[:, [0, 1, 2]], F[:, [0, 2, 3]]]); one = np.array([NEI[np.searchsorted(NEI[:, 0], i)][1] if False else A_.indices[A_.indptr[i]] for i in range(NV)])
def frames(P):
    n = np.zeros_like(P); fn = np.cross(P[F[:, 2]]-P[F[:, 0]], P[F[:, 3]]-P[F[:, 1]]); [np.add.at(n, F[:, i], fn) for i in range(4)]; n /= np.linalg.norm(n, axis=1, keepdims=True)+1e-12; t = P[one]-P; t -= n*(t*n).sum(1, keepdims=True); t /= np.linalg.norm(t, axis=1, keepdims=True)+1e-12; return np.stack([t, np.cross(n, t), n], 2)
if __name__ == '__main__':
    Q = []; r = np.random.default_rng(4)
    for f in sys.argv[1:]: s, qs, xs = load(f); Q += [qs[n] for n in NAMES]
    base = len(Q)
    for i in range(26): q = Q0+(Q[r.integers(base)]-Q0)*r.uniform(.3, 1.1)+r.normal(size=len(Q0))*(QHI-QLO)*.10; q[:3] = 0; Q.append(np.clip(q, QLO, QHI))
    for nm, d in (('knees', dict(kneL=110, kneR=70, thfL=100, thfR=40)), ('sit', dict(kneL=95, kneR=95, thfL=95, thfR=95)), ('bow', dict(spf=40, chf=45, nkf=30)), ('arch', dict(spf=-15, chf=-15)), ('arms', dict(upsL=90, upsR=90, elbL=110, elbR=60)), ('reach', dict(upfL=100, upfR=80, elbL=20, elbR=100))): q = Q0*0; [q.__setitem__(PI[k], v) for k, v in d.items()]; Q.append(q)
    v, j = build(s); v = v.astype(float); R0 = relax(v); fr0 = frames(R0); dl = np.einsum('nij,ni->nj', fr0, v-R0); W0 = WT.astype(float); wide = W0.copy()
    for _ in range(12): wide = wide+(sf > .02)*.6*(L_@wide-wide)
    K = 8; C = np.argsort(-wide, 1)[:, :K]; GG = np.zeros((NV, K, K)); hh = np.zeros((NV, K)); err0 = []; TT_ = []; AA = []
    for q in Q:
        G, pos = pose_mats(q, j); X = np.einsum('bij,nj->nbi', G, v, optimize=True) if False else None; P0 = skin(v.astype(np.float32), j, q)[0].astype(float); Rp = relax(P0); tg_ = Rp+np.einsum('nij,nj->ni', frames(Rp), dl); tg_ = P0+(tg_-P0)*np.clip(sf*1.3, 0, 1); o = pos-np.einsum('bij,bj->bi', G, j); a = np.einsum('nkij,nj->nki', G[C], v)+o[C]; c = a-tg_[:, None]   # sum w = 1, so work around the target
        GG += np.einsum('nki,nli->nkl', c, c); err0.append(np.linalg.norm(P0-tg_, axis=1)); AA.append(a.astype(np.float32)); TT_.append(tg_.astype(np.float32))
    w0 = np.take_along_axis(W0, C, 1); w0 /= w0.sum(1, keepdims=True); w = w0.copy(); reg = 2e-5*len(Q); GG += np.eye(K)*reg; b = w0*reg; step = 1/np.linalg.eigvalsh(GG)[:, -1][:, None]; y = w.copy(); tk = 1.
    def simplex(u): z = -np.sort(-u, 1); cs = np.cumsum(z, 1)-1; k = np.arange(1, K+1); rho = (z-cs/k > 0).sum(1); return np.maximum(u-(cs[np.arange(len(u)), rho-1]/rho)[:, None], 0)
    def solve(w, mask, it):
        y = w.copy(); tk = 1.
        for _ in range(it): wn = simplex(np.where(mask, y-step*(np.einsum('nkl,nl->nk', GG, y)-b), -9)); t2 = (1+np.sqrt(1+4*tk*tk))/2; y = wn+(tk-1)/t2*(wn-w); w = wn; tk = t2
        return w
    w = solve(w, np.ones_like(w, bool), 400); m = np.argsort(np.argsort(-w, 1), 1) < 4; w = solve(np.where(m, w, 0)/np.where(m, w, 0).sum(1, keepdims=True), m, 200)   # four bones at most, like every engine
    WN = np.zeros((NV, NB), np.float32); np.put_along_axis(WN, C, w.astype(np.float32), 1); hold = sf[:, 0] < .02; WN[hold] = WT[hold]; e1 = np.mean([np.linalg.norm(np.einsum('nk,nki->ni', w, a)-t, axis=1)[~hold].mean() for a, t in zip(AA, TT_)]); print('distance to the smooth bend: before %.2f mm, after %.2f mm' % (np.mean([e[~hold].mean() for e in err0])*1000, e1*1000), round(time.time()-t0), 's'); np.save('wt.npy', WN)

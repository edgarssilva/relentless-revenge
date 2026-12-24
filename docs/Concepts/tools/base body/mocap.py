"""Recorded human movement (CMU, free also for games that are sold) on our own body. BVH: y up, faces +z; ours: z up, faces -y"""
from horbit import *
AX = np.array([[1., 0, 0], [0, 0, -1], [0, 1, 0]])   # bvh -> ours
def read(path, step=1, lo=1, hi=None):
    L = open(path, errors='replace').read().split('\n'); names, par, off, ch, st, i = [], [], [], [], [], 0; end = False
    while not L[i].startswith('MOTION'):
        w = L[i].split(); i += 1
        if not w: continue
        if w[0] in ('ROOT', 'JOINT'): names.append(w[1]); par.append(st[-1] if st else -1); st.append(len(names)-1)
        elif w[0] == 'End': st.append(-9)
        elif w[0] == '}': st.pop()
        elif w[0] == 'OFFSET' and st[-1] != -9: off.append([float(x) for x in w[1:4]])
        elif w[0] == 'CHANNELS': ch.append(int(w[1]))
    rows = [l for l in L[i+3:] if len(l) > 20]; T0 = rows[0]; hi = hi or len(rows); idx = list(range(max(lo, 1), min(hi, len(rows)), step)); A = np.array([np.fromstring(l, sep=' ') for l in [T0]+[rows[k] for k in idx]]); return names, par, np.array(off), A, idx
def eul(z, y, x):
    z, y, x = np.radians(z), np.radians(y), np.radians(x); cz, sz, cy, sy, cx, sx = np.cos(z), np.sin(z), np.cos(y), np.sin(y), np.cos(x), np.sin(x)
    return np.stack([np.stack([cz*cy, cz*sy*sx-sz*cx, cz*sy*cx+sz*sx], -1), np.stack([sz*cy, sz*sy*sx+cz*cx, sz*sy*cx-cz*sx], -1), np.stack([-sy, cy*sx, cy*cx], -1)], -2)
def fk(names, par, off, A):
    n = len(names); R = eul(*[A[:, 3:].reshape(len(A), n, 3)[..., k] for k in range(3)]); G = np.zeros_like(R); P = np.zeros((len(A), n, 3))
    for i, p in enumerate(par):
        if p < 0: G[:, i] = R[:, i]; P[:, i] = A[:, :3]
        else: G[:, i] = G[:, p]@R[:, i]; P[:, i] = P[:, p]+G[:, p]@off[i]
    return AX@G@AX.T, P@AX.T
def between(a, b):
    a, b = unit(a), unit(b); v = np.cross(a, b); c = a@b; K = np.array([[0, -v[2], v[1]], [v[2], 0, -v[0]], [-v[1], v[0], 0]]); return np.eye(3)+K+K@K/(1+c)
def twist(R, a):   # how far each rotation turns about axis a
    w = 1+np.trace(R, axis1=1, axis2=2); v = np.stack([R[:, 2, 1]-R[:, 1, 2], R[:, 0, 2]-R[:, 2, 0], R[:, 1, 0]-R[:, 0, 1]], 1)@a; return 2*np.arctan2(v, np.maximum(w, 1e-9))
def about(a, t): K = np.array([[0, -a[2], a[1]], [a[2], 0, -a[0]], [-a[1], a[0], 0]]); t = np.asarray(t)[:, None, None]; return np.eye(3)+np.sin(t)*K+(1-np.cos(t))*(K@K)
GRIP = pose_mats(Q0, build(S0)[1])
def onto(names, par, off, A, j, grip=101, clav=.6):
    """recorded clip -> turn of every bone of ours (T, NB, 3, 3) and where the hips are"""
    N = {n: i for i, n in enumerate(names)}; G, P = fk(names, par, off, A); D_ = G[1:]@np.swapaxes(G[:1], 2, 3); PT_, T = P[0], len(A)-1; O = np.repeat(np.eye(3)[None, None], T, 0).repeat(NB, 1); d = lambda b, c: j[B[c]]-j[B[b]]
    O[:, 0] = D_[:, N['Hips']]
    for b, n in dict(chest='Spine', chest2='Spine1', neck='Neck', neck2='Neck1', head='Head').items(): O[:, B[b]] = D_[:, N[n]]
    lb = D_[:, N['LowerBack']]; O[:, B['spine2']] = lb; O[:, B['spine']] = half(O[:, 0], lb)
    q = Q0*0; q[[PI['gripL'], PI['gripR']]] = grip; gm, _ = pose_mats(q, j)
    full = np.swapaxes(O[:, 0], 1, 2)@O[:, B['chest2']]   # the back bends as one long curve, not in one crease at the belt
    for b, w in (('spine', .2), ('spine2', .45), ('chest', .74)): O[:, B[b]] = O[:, 0]@slerp(full, w)
    for s, W_ in (('L', 'Left'), ('R', 'Right')):
        sx = np.array([1., 0, 0])*SGN_[s]; ua, fa = d('upper.'+s, 'fore.'+s), d('fore.'+s, 'hand.'+s); hd_ = j[B[f'finger3-1.{s}']]-j[B['hand.'+s]]
        O[:, B['shoulder.'+s]] = O[:, B['chest2']]@slerp(np.swapaxes(O[:, B['chest2']], 1, 2)@D_[:, N[W_+'Shoulder']], clav)
        A1, A2, A3 = between(ua, sx), between(fa, sx), between(hd_, sx); up = D_[:, N[W_+'Arm']]@A1; fo = D_[:, N[W_+'ForeArm']]@A2; wr = D_[:, N[W_+'Hand']]@A2; ha = D_[:, N[W_+'FingerBase']]@A3
        a = unit(ua); rel = np.swapaxes(O[:, B['shoulder.'+s]], 1, 2)@up; O[:, B['upper2.'+s]] = up; O[:, B['upper.'+s]] = up@about(a, -.55*twist(rel, a))
        a = unit(fa); tw = twist(np.swapaxes(fo, 1, 2)@wr, a); O[:, B['fore.'+s]] = fo@about(a, .4*tw); O[:, B['fore2.'+s]] = fo@about(a, tw); ha = O[:, B['fore2.'+s]]@slerp(np.swapaxes(O[:, B['fore2.'+s]], 1, 2)@ha, .45); O[:, B['hand.'+s]] = ha   # recorded wrists are noisy: keep half the bend
        for f in range(1, 6):
            for k in range(1, 4): i = B[f'finger{f}-{k}.{s}']; O[:, i] = ha@gm[B['hand.'+s]].T@gm[i]
        L1, L2 = between(d('thigh.'+s, 'shin.'+s), PT_[N[W_+'Leg']]-PT_[N[W_+'UpLeg']]), between(d('shin.'+s, 'foot.'+s), PT_[N[W_+'Foot']]-PT_[N[W_+'Leg']]); th, sh = D_[:, N[W_+'UpLeg']]@L1, D_[:, N[W_+'Leg']]@L2
        a = unit(d('thigh.'+s, 'shin.'+s)); rel = np.swapaxes(O[:, 0], 1, 2)@th; O[:, B['thigh2.'+s]] = th; O[:, B['thigh.'+s]] = th@about(a, -.55*twist(rel, a)); O[:, B['knee.'+s]] = half(th, sh); O[:, B['shin.'+s]] = sh; O[:, B['foot.'+s]] = D_[:, N[W_+'Foot']]; O[:, B['toe.'+s]] = D_[:, N[W_+'ToeBase']]
    leg = lambda p, a, b, c: np.linalg.norm(p[a]-p[b])+np.linalg.norm(p[b]-p[c]); k = leg(j, B['thigh.L'], B['shin.L'], B['foot.L'])/leg(PT_, N['LeftUpLeg'], N['LeftLeg'], N['LeftFoot']); return O, P[1:, N['Hips']]*k, k
SGN_ = dict(L=1, R=-1)
def slerp(R, t):
    w = np.arccos(np.clip((np.trace(R, axis1=1, axis2=2)-1)/2, -1, 1)); v = np.stack([R[:, 2, 1]-R[:, 1, 2], R[:, 0, 2]-R[:, 2, 0], R[:, 1, 0]-R[:, 0, 1]], 1); v /= np.linalg.norm(v, axis=1, keepdims=True)+1e-12; K = np.zeros_like(R); K[:, 0, 1], K[:, 0, 2], K[:, 1, 0], K[:, 1, 2], K[:, 2, 0], K[:, 2, 1] = -v[:, 2], v[:, 1], v[:, 2], -v[:, 0], -v[:, 1], v[:, 0]; w = (w*t)[:, None, None]; return np.eye(3)+np.sin(w)*K+(1-np.cos(w))*(K@K)
def half(A_, B_): return A_@slerp(np.swapaxes(A_, 1, 2)@B_, .5)
def place(O, root, j):   # bone positions from turns
    P = np.zeros((len(O), NB, 3)); P[:, 0] = root
    for i, pa in enumerate(PARENT):
        if pa >= 0: P[:, i] = P[:, pa]+O[:, pa]@(j[i]-j[pa])
    return P
def mesh(v, j, G, pos): A = np.concatenate([G, (pos-np.einsum('bij,bj->bi', G, j))[:, :, None]], 2).astype(np.float32); M = (WT@A.reshape(NB, 12)).reshape(-1, 3, 4); return np.einsum('nij,nj->ni', M[:, :, :3], v)+M[:, :, 3]
MIR = [B[b[:-1]+'LR'['RL'.index(b[-1])]] if b[-2:] in ('.L', '.R') else i for b, i in B.items()]; FL = np.diag([-1., 1, 1])
def mirror(O, root): return FL@O[:, MIR]@FL, root*[-1, 1, 1]
def look(P, yaw, pit, W=300, H=330, s=150, tint=None, mid=None):
    q = np.zeros(len(PN)); q[0] = yaw; q[1] = pit; C = view(P, q, mid); return shade(C, W, H, (s, W/2, H-26 if pit < 50 else H/2), tint=tint)[0]
def heading(G): h = G[0]@-Y+.5*(G[4]@-Y); return np.degrees(np.arctan2(h[0], -h[1]))
FS = {s: (lambda f: f[np.argsort((WT[f][:, B['toe.'+s]]))][::max(len(f)//90, 1)])(FT[s]) for s in 'LR'}
def soles(v, j, O, P, s):   # points of one foot in every frame
    f = FS[s]; a, b = B['foot.'+s], B['toe.'+s]; w = WT[f][:, [a, b]]; w = w/w.sum(1, keepdims=True); return sum(w[None, :, k, None]*(P[:, None, i]+np.einsum('tij,nj->tni', O[:, i], v[f]-j[i])) for k, i in enumerate((a, b)))
def aim(a, b):   # smallest turn from a to b, many at once
    a, b = [x/np.linalg.norm(x, axis=1, keepdims=True) for x in (a, b)]; v = np.cross(a, b); c = (a*b).sum(1)[:, None, None]; K = np.zeros((len(a), 3, 3)); K[:, 0, 1], K[:, 0, 2], K[:, 1, 0], K[:, 1, 2], K[:, 2, 0], K[:, 2, 1] = -v[:, 2], v[:, 1], v[:, 2], -v[:, 0], -v[:, 1], v[:, 0]; return np.eye(3)+K+K@K/(1+c)
def legik(O, P, j, s, ank):   # put the ankle there: bend the knee in its own plane, then turn the whole leg
    t, t2, kn, sh, ft = [B[f'{x}.{s}'] for x in ('thigh', 'thigh2', 'knee', 'shin', 'foot')]; h, k, a = P[:, t], P[:, sh], P[:, ft]; u, w = k-h, a-k; lu, lw = np.linalg.norm(u, axis=1), np.linalg.norm(w, axis=1); d = ank-h; L = np.clip(np.linalg.norm(d, axis=1), abs(lu-lw)+.02, (lu+lw)*.997)
    n = np.cross(u, w); nn = np.linalg.norm(n, axis=1, keepdims=True); ax_ = O[:, sh]@np.array([1., 0, 0]); n = np.where(nn > .02, n/np.maximum(nn, 1e-9), ax_); now = np.arccos(np.clip((u*w).sum(1)/lu/lw, -1, 1)); want = np.arccos(np.clip((L*L-lu**2-lw**2)/(2*lu*lw), -1, 1)); dl = want-now; K = np.zeros((len(n), 3, 3)); K[:, 0, 1], K[:, 0, 2], K[:, 1, 0], K[:, 1, 2], K[:, 2, 0], K[:, 2, 1] = -n[:, 2], n[:, 1], n[:, 2], -n[:, 0], -n[:, 1], n[:, 0]; dl = dl[:, None, None]; Rd = np.eye(3)+np.sin(dl)*K+(1-np.cos(dl))*(K@K)
    w2 = np.einsum('tij,tj->ti', Rd, w); Ra = aim(u+w2, d); O = O.copy(); O[:, t] = Ra@O[:, t]; O[:, t2] = Ra@O[:, t2]; O[:, sh] = Ra@Rd@O[:, sh]; O[:, kn] = half(O[:, t2], O[:, sh]); return O
def smooth(x, n): k = np.hanning(n+2)[1:-1]; k /= k.sum(); return np.stack([np.convolve(np.pad(c, n//2, 'edge'), k, 'valid')[:len(x)] for c in x.reshape(len(x), -1).T], 1).reshape(x.shape)
def grounded(v, j, O, root, fps, drop=0., lock=True):
    """feet stay where they step: floor level, no sinking, no sliding; drop lowers the hips on the same steps"""
    P = place(O, root, j); S_ = {s: soles(v, j, O, P, s) for s in 'LR'}; lowz = np.minimum(S_['L'][..., 2].min(1), S_['R'][..., 2].min(1)); fl = np.percentile(lowz, 12); root = root-[0, 0, fl]; P = place(O, root, j); tg = {}; info = {}
    for s in 'LR':
        a = P[:, B['foot.'+s]].copy(); z = S_[s][..., 2].min(1)-fl; ball = P[:, B['toe.'+s]]; sp = np.linalg.norm(np.gradient(ball[:, :2], axis=0), axis=1)*fps; c = (z < .035) & (smooth(sp[:, None], 5)[:, 0] < .45); T = len(a); i = 0; off = np.zeros((T, 3)); w = np.zeros(T)
        while lock and i < T:
            if not c[i]: i += 1; continue
            k = i
            while k < T and c[k]: k += 1
            if k-i >= max(3, int(.06*fps)): m = ball[i:k, :2].mean(0); off[i:k, :2] = m-ball[i:k, :2]; w[i:k] = 1
            i = k
        off[:, 2] = np.where(w > 0, -z, np.maximum(-z, 0)); sm = max(3, int(.10*fps)); off = smooth(off, sm) if T > sm else off; tg[s] = a+off; info[s] = c
    if drop: root = root-[0, 0, drop]
    P = place(O, root, j)
    for s in 'LR': O = legik(O, P, j, s, tg[s]); P = place(O, root, j)
    left = {s: soles(v, j, O, P, s) for s in 'LR'}; return O, root, P, info, left

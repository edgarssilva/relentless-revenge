import json, sys; from human import *; from human import _T
def bones_of(s):
    v, j = build(s); L = lambda a, b: float(np.linalg.norm(j[B[a]]-j[B[b]])); a = np.concatenate([np.maximum(-s[:NT], 0), np.maximum(s[:NT], 0)]).astype(np.float32); m, w, size = s[NT:]; f = lambda x: np.array([max(1-2*x, 0), 2*x if x < .5 else 2-2*x, max(2*x-1, 0)], np.float32); P = (V0+(a@_T+np.outer(f(m), f(w)).ravel()@MAC.reshape(9, -1)).reshape(-1, 3))*np.float32(size); H = HJ@P; h = float(np.ptp(v[:, 2])); k = 1/h
    ft = v[(WT[:, B['foot.L']]+WT[:, B['toe.L']]) > .6]; return dict(height=h, upperarm=float(np.linalg.norm(H[MB.index('shoulder01.L')]-H[MB.index('lowerarm01.L')]))*k, forearm=L('fore.L', 'hand.L')*k, thigh=L('thigh.L', 'shin.L')*k, shin=L('shin.L', 'foot.L')*k, foot=float(np.ptp(ft[:, 1]))*k, neck=L('neck', 'head')*k, shoulders=float(2*H[MB.index('shoulder01.L')][0])*k)
REAL = dict(upperarm=.186, forearm=.146, thigh=.245, shin=.246, foot=.152)
if __name__ == '__main__':
    print('real     ', REAL)
    for p in sys.argv[1:]: d = json.load(open(p))['shape']; print(p, {k: round(x, 3) for k, x in bones_of(np.array([d.get(k, SHAPE[k][0]) for k in SN])).items()})
    z = dict(d); [z.update({k: 0}) for k in ('upperarm-length', 'lowerarm-length', 'upperleg-height', 'lowerleg-height', 'neck-height')]; print('sliders 0', {k: round(x, 3) for k, x in bones_of(np.array([z[k] for k in SN])).items()})

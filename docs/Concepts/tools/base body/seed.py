"""seed.py in out pose starts : search one pose again from many different leans and sizes"""
from hfit import *
def job(a):
    n, s, q, x, ch, sc, seed = a; q = q.copy(); x = x.copy(); [q.__setitem__(PI[k], np.clip(v, QLO[PI[k]], QHI[PI[k]])) for k, v in ch.items()]; x[:3] = [np.clip(x[0]*sc, 90, 190), 144+(x[1]-144)*sc, H*.96+(x[2]-H*.96)*sc]
    n, b, q, x = limb_job((n, s, q, x, 0, 16)); n, b, q, x = limb_job((n, s, q, x, 0, 14)); return b, ch, sc, q, x
if __name__ == '__main__':
    s, qs, xs = load(sys.argv[1]); n = sys.argv[3]; L = [(n, s, qs[n], xs[n], ch, sc, 0) for ch in eval(sys.argv[4]) for sc in eval(sys.argv[5])]; t0 = time.time()
    with Pool(20) as p: R = sorted(p.map(job, L, chunksize=1), key=lambda r: r[0])
    for r in R[:8]: print(round(r[0][0] if isinstance(r[0], tuple) else r[0], 3), r[1], r[2])
    PK = int(os.environ.get('PICK', 0)); qs[n], xs[n] = R[PK][3], R[PK][4]; save(sys.argv[2], s, qs, xs); report(s, qs, xs); print(round(time.time()-t0), 's')
    outs = [shade(view(*(lambda P, pos, G: (P, r[3], pos[0]))(*skin(*build(s), r[3]))), 1152, 1024, r[4][:3]*4, r[4][3], tint=shorts(*build(s)))[0] for r in R[:3]]; d = cv2.imread(f'../targets/{n}.png'); cv2.imwrite('view.png', cv2.resize(np.vstack([np.hstack([d]+outs), np.hstack([d]+[cv2.addWeighted(d, .5, o, .5, 0) for o in outs])]), None, fx=.5, fy=.5, interpolation=cv2.INTER_AREA))

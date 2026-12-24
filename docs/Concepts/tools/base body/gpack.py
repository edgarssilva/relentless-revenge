"""gpack.py round candidate best : blind sheets, each pose from the drawing's camera AND from its own front, side, back and top on a floor"""
import random; from horbit import *
def cell(a):
    n, f = a; s, qs, xs = load(f+'.json'); q, x = qs[n], xs[n]; v, j = build(s); P, pos, G = skin(v, j, q); tint = shorts(v, j); d = cv2.imread(f'../targets/{n}.png'); im = shade(view(P, q, pos[0]), 1152, 1024, x[:3]*4, x[3], tint=tint)[0]
    fr = [cv2.resize(i, (640, 569), interpolation=cv2.INTER_AREA) for i in (d, im, cv2.addWeighted(d, .45, im, .55, 0))]; h = G[0]@-Y; fwd = np.degrees(np.arctan2(h[0], -h[1])); mid = np.array([(P[:, 0].min()+P[:, 0].max())/2, (P[:, 1].min()+P[:, 1].max())/2, P[:, 2].min()]); o = []
    for yaw, pit in ((0, 0), (90, 0), (180, 0), (-40, 20), (0, 88)):
        r = q.copy(); r[0] = yaw-fwd; r[1] = pit; r[2] = 0; C = view(P, r, mid); im = shade(C, 500, 520, (235, 250, 478 if pit < 10 else 440 if pit < 50 else 260), tint=tint)[0].copy()
        if pit < 10: cv2.line(im, (8, 480), (492, 480), (70, 70, 70), 2)
        o.append(im)
    return fr, np.hstack(o)
def lab(im, t): h = np.full((40, im.shape[1], 3), 255, np.uint8); cv2.putText(h, t, (12, 29), cv2.FONT_HERSHEY_SIMPLEX, .8, (0, 0, 0), 2, cv2.LINE_AA); return np.vstack([h, im])
if __name__ == '__main__':
    r, a, b = sys.argv[1:4]; o = [a, b]; random.SystemRandom().shuffle(o); os.makedirs(f'eval/{r}', exist_ok=True); json.dump(dict(A=o[0], B=o[1]), open(f'key/{r}.json', 'w'))
    with Pool(12) as p: R = p.map(cell, [(n, k) for n in NAMES for k in o], chunksize=1)
    for i, n in enumerate(NAMES):
        A, B_ = R[2*i], R[2*i+1]; top = np.hstack([lab(A[0][0], 'DRAWING'), lab(A[0][1], 'A, same view'), lab(A[0][2], 'A under the drawing'), ]); top2 = np.hstack([lab(A[0][0], 'DRAWING'), lab(B_[0][1], 'B, same view'), lab(B_[0][2], 'B under the drawing')]); w = 2500
        L = [lab(cv2.resize(np.hstack([top[:, 0:640], top[:, 640:], top2[:, 640:]]), (w, int(609*w/3200)), interpolation=cv2.INTER_AREA), f'POSE {i+1}'), lab(A[1], 'A on a level floor: front, side, back, three quarter, from above'), lab(B_[1], 'B on a level floor: front, side, back, three quarter, from above')]; cv2.imwrite(f'eval/{r}/pose {i+1}.png', cv2.resize(np.vstack(L), None, fx=.8, fy=.8, interpolation=cv2.INTER_AREA))

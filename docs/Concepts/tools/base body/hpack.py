"""hpack.py round candidate best: blind side by sides of the bodies"""
import sys, os, json, random, cv2, numpy as np; sys.path.insert(0, '..'); from targets import NAMES
r, a, b = sys.argv[1:4]; o = [a, b]; random.SystemRandom().shuffle(o); os.makedirs(f'eval/{r}', exist_ok=True); os.makedirs('key', exist_ok=True); json.dump(dict(A=o[0], B=o[1]), open(f'key/{r}.json', 'w'))
def lab(im, t): h = np.full((44, im.shape[1]), 255, np.uint8); cv2.putText(h, t, (12, 32), cv2.FONT_HERSHEY_SIMPLEX, .9, 0, 2, cv2.LINE_AA); return np.vstack([h, im])
g = lambda f: cv2.resize(cv2.imread(f, 0), None, fx=.75, fy=.75, interpolation=cv2.INTER_AREA)
for i, n in enumerate(NAMES, 1):
    d = g(f'../targets/{n}.png'); m = [g(f'rounds/{k} {n}.png') for k in o]; ov = [cv2.addWeighted(d, .5, x, .5, 0) for x in m]
    cv2.imwrite(f'eval/{r}/pose {i}.png', np.vstack([np.hstack([lab(d, 'DRAWING'), lab(m[0], 'MODEL A'), lab(m[1], 'MODEL B')]), np.hstack([lab(d*0+226, ''), lab(ov[0], 'A UNDER THE DRAWING'), lab(ov[1], 'B UNDER THE DRAWING')])]))
cv2.imwrite(f'eval/{r}/standing.png', np.vstack([lab(g(f'rounds/{k} turn.png'), 'MODEL '+l) for k, l in zip(o, 'AB')]))

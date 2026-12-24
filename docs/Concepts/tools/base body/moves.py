"""moves.py clips_folder out_folder : recorded movement of real people put on our body, one .npz per move.
Show them with:  blender --background base_body.blend --python hposes.py -- "out_folder/Run.npz" "out_folder/Run" 460
The clips are the BVH version of the CMU library (mocap.cs.cmu.edu), free to use, also in games that are sold. They are not in this repo (3 GB)."""
import glob, os, sys; from mocap import *
# name, clip, middle frame (120 a second), M = left and right swapped, frames before and after, camera angle
MOVES = [('Low strike', '124_13', 640, '', 110, 100, 35), ('Sword swing', '02_08', 880, '', 90, 100, 30), ('Run', '102_30', 121, 'M', 100, 100, 55), ('Reach', '144_29', 1190, 'M', 110, 90, 55), ('Drop low', '78_25', 95, 'M', 90, 100, 35), ('Worn out walk', '77_20', 330, '', 110, 110, 50)]
def move(m, src, out):
    t, c, f, mi, a, b, yaw = m; s, _, _ = load(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'base_body.json')); v, j = build(s); p = glob.glob(f'{src}/**/{c}.bvh', recursive=True)[0]; *R, idx = read(p, step=4, lo=max(1, f-a), hi=f+b+1); O, root, k = onto(*R, j)
    if mi: O, root = mirror(O, root)
    O, root, P, _, z = grounded(v, j, O, root, 30); h = heading(O[a//4]); c_ = smooth(P[:, 0, :2], 15); np.savez(f'{out}/{t}.npz', G=O.astype(np.float32), P=P.astype(np.float32), bones=BONES, c=c_, yaw=np.full(len(O), h-yaw), pitch=16, wide=2.6); print(t, len(O), 'pictures, deepest foot %.1f cm' % (min(z['L'][..., 2].min(), z['R'][..., 2].min())*100))
if __name__ == '__main__': os.makedirs(sys.argv[2], exist_ok=True); [move(m, sys.argv[1], sys.argv[2]) for m in MOVES]

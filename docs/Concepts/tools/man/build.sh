# bash build.sh [moves|hood|hold|game ...] : makes assets/models/player/hero.blend and hero.glb again. no word = all of it, in this order
#   moves  step.py       the poses, how long each is held, where hips and feet are -> mo/s_*.npz
#   hood   hood.py       cut and folds of the hood, hood_down.py blows it off in six drawings, then hair, clothes and skeleton -> man.blend
#   hold   hold.py       puts the blades in his fists, wrists stay possible -> mo/h_*.npz
#   game   make_hero.py  the eight clips of the game -> hero.blend, then hero.glb
# start/ holds what came before: the free body and animations turned into rig0.blend, parts.npz, mesh0.npz, wt.npz and mo/k_*.npz. it needs the downloads linked in Base model 03 and 04,
#   is here to read, and is not needed for a change to the poses, the hood, the hands or the game model
# PYTHON = a python with numpy, scipy, scikit-image, opencv-python-headless and numba
cd "$(dirname "$0")" || exit 1; set -e -o pipefail; RUN=${PYTHON:-python3}; OUT=${OUT:-../../../../assets/models/player}; export PYTHONDONTWRITEBYTECODE=1
B() { blender --background "$@" 2>&1 | grep -vE "^$|^Blender|Read blend|Saved|quit" | grep -E "rror|line |hood|CLIP|BLEND|good|assert" || true; }
for w in ${@:-moves hood hold game}; do case $w in
 moves) $RUN step.py;;
 hood) $RUN hood.py; B --python hood_low.py; $RUN hood_down.py; B --python hood_low.py -- down; B rig0.blend --python-exit-code 1 --python man.py; [ -f man.blend ];;
 hold) $RUN hold.py > hold.txt; grep -c off hold.txt;;
 game) [ -f man.blend ] || bash build.sh hood; B man.blend --python-exit-code 1 --python make_hero.py -- "$OUT/hero.blend"; B "$OUT/hero.blend" --python-exit-code 1 -P "$OUT/build_hero.py";;
esac; done

#!/bin/bash
# build.sh out_folder : base_body.json -> base_body.blend + base_body.glb, then loads the GLB back and bends it
# needs Blender 5.2 and a Python with numpy, scipy, numba, opencv and pillow (set PY to use another one)
set -e; H=$(cd "$(dirname "$0")" && pwd); O=$(mkdir -p "$1" && cd "$1" && pwd); PY=${PY:-python3}; export PYTHONDONTWRITEBYTECODE=1
"$PY" "$H/hexport.py" "$H/base_body.json" "$O/body.pkl" > /dev/null
blender --background --python "$H/hmake.py" -- "$O/body.pkl" "$O/base_body.blend" 2>&1 | grep -E "FACES|Error"
(blender --background "$O/base_body.blend" --python "$H/hglb.py" -- "$O/base_body.glb" 2>&1 | grep -E "^GLB|Error") & "$PY" "$H/hbend.py" "$H/base_body.json" "$O/bend.pkl"; wait
blender --background --python "$H/hcheck.py" -- "$O/base_body.glb" "$O/bend.pkl" "$O/bend" 2>&1 | grep -E "IN FILE|ANIMATION|POSE|Error"

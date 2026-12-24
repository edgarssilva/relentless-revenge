"""Fetch the menu screenshots for UI system 01 (UI 53 to UI 64). They belong to their studios and stay out of git.
PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow python references.py"""
import importlib.util, json, os
here = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('refs', os.path.join(here, '..', 'references.py')); R = importlib.util.module_from_spec(spec); spec.loader.exec_module(R)
R.OUT = os.path.join(R.DOCS, 'Media', 'References', 'UI')
for g in json.load(open(os.path.join(here, 'references.json'))):
    for r in g['items']: R.fetch(r)
    R.sheet(g, row=400)

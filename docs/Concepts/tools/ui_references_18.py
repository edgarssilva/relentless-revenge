"""Fetch the UI reference screenshots in ui_references.json and lay them out as numbered sheets, for UI 01.

They belong to their owners and stay out of git. Run this to get them back on another machine:
PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow python ui_references_18.py
"""
import json, os
from concurrent.futures import ThreadPoolExecutor
import references as R

R.OUT = os.path.join(R.DOCS, 'Media', 'References', 'UI')
GROUPS = json.load(open(os.path.join(R.HERE, 'ui_references.json')))

if __name__ == '__main__':
    os.makedirs(R.OUT, exist_ok=True)
    with ThreadPoolExecutor(8) as p:
        list(p.map(R.fetch, [r for g in GROUPS for r in g['items']]))
        list(p.map(lambda g: R.sheet(g, row=300 if len(g['items']) == 7 else 400), GROUPS))

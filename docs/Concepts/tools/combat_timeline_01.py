"""Combat 01: how long every move holds him, as one picture.

Times come from src/player/combat.rs (cuts, flip) and src/movement/easing.rs
plus src/controller.rs (dash at the starting speed of 36).

    python3 combat_timeline_01.py > timeline.svg && rsvg-convert -w 2200 timeline.svg -o Timeline.png
"""

WAIT, ACT, WALK = "#d95926", "#3987e5", "#199e70"
INK, DIM, BACK, GRID = "#f1f2f4", "#a4a9b3", "#14161c", "#2b2f39"
DASH = 44 / (36 * 2 ** 0.5 * 1.55)
ROWS = [
    ("First cut", [(WAIT, .16), (ACT, .20), (WALK, .12)]),
    ("Second cut", [(WAIT, .14), (ACT, .20), (WALK, .12)]),
    ("Third cut", [(WAIT, .18), (ACT, .20), (WALK, .14)]),
    ("Flip", [(WAIT, .48), (ACT, .20), (WALK, .12)]),
    ("Dash", [(WAIT, DASH * 20 / 60), (ACT, DASH * 16 / 60), (WAIT, DASH * 24 / 60)]),
]
LEFT, TOP, SCALE, STEP, TALL = 150, 118, 980, 58, 24

out = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1100 470" font-family="Liberation Sans, sans-serif">',
       f'<rect width="1100" height="470" fill="{BACK}"/>',
       f'<text x="32" y="42" font-size="22" font-weight="bold" fill="{INK}">The flip and the dash make him wait before anything happens</text>']
x = 32
for color, words in ((WAIT, "Stuck, nothing happens"), (ACT, "Hits, or travels"), (WALK, "Can walk, but not dash or cut")):
    out.append(f'<rect x="{x}" y="62" width="14" height="14" rx="3" fill="{color}"/>'
               f'<text x="{x + 22}" y="74" font-size="15" fill="{DIM}">{words}</text>')
    x += 60 + len(words) * 7.6
bottom = TOP + STEP * len(ROWS)
for tenth in range(0, 9, 2):
    gx = LEFT + tenth / 10 * SCALE
    out.append(f'<line x1="{gx}" x2="{gx}" y1="{TOP - 12}" y2="{bottom}" stroke="{GRID}"/>'
               f'<text x="{gx}" y="{bottom + 24}" font-size="14" text-anchor="middle" fill="{DIM}">{tenth / 10:.1f} s</text>')
for row, (name, parts) in enumerate(ROWS):
    y = TOP + row * STEP + 6
    out.append(f'<text x="{LEFT - 16}" y="{y + 18}" font-size="16" text-anchor="end" fill="{INK}">{name}</text>')
    at = 0
    for color, long in parts:
        px, wide = LEFT + at * SCALE, long * SCALE - 2
        out.append(f'<rect x="{px:.1f}" y="{y}" width="{wide:.1f}" height="{TALL}" rx="4" fill="{color}"/>'
                   f'<text x="{px + wide / 2:.1f}" y="{y + 39}" font-size="13" text-anchor="middle" fill="{DIM}">{long:.2f}</text>')
        at += long
out.append(f'<text x="32" y="{bottom + 52}" font-size="13" fill="{DIM}">At the starting speed, no relics. The dash gets faster with his speed and in Revenge.</text></svg>')
print("\n".join(out))

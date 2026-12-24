[[00 Start here|Home]]  /  [[Practice rooms]]    #playable

# Visual controls

| Key | Compare |
| --- | --- |
| F1 | Pixel styling on or off. The Keep backdrop and dust remain |
| F2 | Collision and tile guides. Cyan rooms, violet bridges |
| F3 | 640 × 360 → 960 × 540 → 480 × 270 → 1920 × 1080 |
| F4 | Lightning on his body: only in Revenge → always → off |
| F7 | Stepped or smooth character poses independent of F1 |
| F8 | Seal → vortex → rift in a run with an exit |
| F9 | Camera-facing blade roll on or off for either rogue |

The four resolutions cover the same **192 world units** horizontally. Frame holds change the poses while movement and collision keep updating.

## Change a color

Open `assets/colors.yaml` while the game runs, change a color and save. The game changes at once. Every color has a name there, the two blades first.

- A color is `"#d23549"`. Three in a row are shadow, normal and light.
- A name such as `palette.crimson.3` points to another color, so one change reaches many places.
- A mistake never breaks the game. It keeps the last good colors and the terminal says which name is wrong.
- The world is drawn with the 48 colors from `night` to `amber` in `palette`, and lamps add `lamplight`. Creatures and stones move to the closest one, so change them in `palette`. The hero, his daggers and the screen show exactly what you write.

![[Weapon colors from the file.png]]

Top: the game now. Bottom: only `metal`, `back`, `edge` and `glow` of the two blades changed in the file, a try and not a pick.

## Inspect the blades

Run `cargo run -- --combat-playtest` for the scarf rogue at 640 × 360. Add `--blade-study` for the earlier rig at 960 × 540. Toggle F9 while facing the same direction. Use F3 to compare silhouettes at the same resolution.

[[Bloodthorn and Ashen]] · [[Combat feedback]] · [[pixel-rendering|Renderer notes]]

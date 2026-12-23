[[00 Start here|Home]]  /  [[Practice rooms]]    #playable

# Visual controls

| Key | Compare |
| --- | --- |
| F1 | Pixel styling on or off. The Keep backdrop and dust remain |
| F2 | Collision and tile guides. Cyan rooms, violet bridges |
| F3 | 640 × 360 → 960 × 540 → 480 × 270 → 1920 × 1080 |
| F4 | Reactive lightning → sustained → off |
| F7 | Stepped or smooth character poses independent of F1 |
| F8 | Seal → vortex → rift in a run with an exit |
| F9 | Camera-facing blade roll on or off for either rogue |

The four resolutions cover the same **192 world units** horizontally. Frame holds change the poses while movement and collision keep updating.

## Inspect the blades

Run `cargo run -- --combat-playtest` for the scarf rogue at 640 × 360. Add `--blade-study` for the earlier rig at 960 × 540. Toggle F9 while facing the same direction. Use F3 to compare silhouettes at the same resolution.

[[Bloodthorn and Ashen]] · [[Combat feedback]] · [[pixel-rendering|Renderer notes]]

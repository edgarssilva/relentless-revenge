[[00 Start here|Home]]  /  [[Source map]]    #reference

# Asset builds

Run from the repository root when deliberately rebuilding assets. Blender scripts can replace existing meshes and project files.

| Set | Command |
| --- | --- |
| Player and both blades | See [below](#The%20player) |
| Opening enemies and Slime | `blender -b -P assets/models/enemies/build_enemies.py` |
| Regional kit | `blender -b -P assets/models/enemies/build_regions.py` |
| Garden | `blender -b -P assets/models/garden/build_garden.py` |

## The player

`assets/models/player/` has four files: `hero.blend` with the man, his blades and all moves, `hero.glb` which the game loads, `blades.blend` with only the blades, and `build_hero.py`.

**Changed something by hand in `hero.blend`?** Make the game file again:

`blender -b assets/models/player/hero.blend --python-exit-code 1 -P assets/models/player/build_hero.py`

It also checks the moves, the held poses, the names and the colors, and stops if something is wrong.

**Want to change the poses, the hood or how he holds the blades?** Everything is made by scripts in `docs/Concepts/tools/man`:

`PYTHON=<python with numpy and scipy> bash build.sh [moves|hood|hold|game]`

Without a word it does all four steps. The first lines of the file say what each one does. **This writes over `hero.blend` and `hero.glb`**, so save changes made by hand first.

**The cape** is not in Blender. It is `cape.png`, made by `docs/Concepts/tools/cape` and moved by the game itself. See [[Cape 01]].

## The old heroes

The scarf rogue, his daggers, the first body and the older tests were removed on 24 December 2026. The last commit that has them is `d0b9282`:

`git checkout d0b9282 -- assets/models/player`

That brings back the files, not the hero in the game. For that, start the whole game from that commit.

## Checks

- **Color** · `cargo test rendering::palette` checks the lookup and neighboring swatches. Keep the Rust and shader rules paired.
- **Layouts** · `cargo test --locked` includes seeded generation checks. Save depth, seed and configuration for a regression case.
- **Meshes** · Keep material order aligned with the Rust loader. Compare grip, pose and lighting with [[Visual controls]].
- **Player** · `build_hero.py` checks its own result, see above.

[[Archive/player-concepts/README|Older player files]] · [[pixel-rendering#Buffer contracts|Shader contracts]] · [[floor-generation|Domain example]]

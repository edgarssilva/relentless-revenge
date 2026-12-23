[[00 Start here|Home]]  /  [[Source map]]    #reference

# Asset builds

Run from the repository root when deliberately rebuilding assets. Blender scripts can replace existing meshes and project files.

| Set | Command |
| --- | --- |
| Playable scarf rogue | `blender -b --python-exit-code 1 -P assets/models/player/build_rogue.py -- --scarf` |
| Earlier dual daggers | `blender -b -P assets/models/player/build_rogue.py` |
| Bloodthorn and Ashen | `blender -b --python-exit-code 1 -P assets/models/player/build_rogue.py -- --set-021` |
| Opening enemies and Slime | `blender -b -P assets/models/enemies/build_enemies.py` |
| Regional kit | `blender -b -P assets/models/enemies/build_regions.py` |
| Garden | `blender -b -P assets/models/garden/build_garden.py` |

## Checks

- **Color** · `cargo test rendering::palette` checks the lookup and neighboring swatches. Keep the Rust and shader rules paired.
- **Layouts** · `cargo test --locked` includes seeded generation checks. Save depth, seed and configuration for a regression case.
- **Meshes** · Keep material order aligned with the Rust loader. Compare grip, pose and lighting with [[Visual controls]].
- **Scarf rogue** · `blender -b --factory-startup --python-exit-code 1 -P assets/models/player/check_scarf.py` checks the exported rig and all eight clips without saving changes.

[[Archive/player-concepts/README|Player files]] · [[pixel-rendering#Buffer contracts|Shader contracts]] · [[floor-generation|Domain example]]

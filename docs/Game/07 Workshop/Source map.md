[[00 Start here|Home]]  /  [[Vault guide]]

# Source map

Paths are relative to the repository root. Game files sit outside the vault. The tables describe the working copy inspected on **24 December 2026**.

**Trace a system** · [[Combat implementation|From input to impact]] · [[Rendering pipeline|From camera to color]]

## Gameplay data

| Topic | Main files |
| --- | --- |
| Layout, domains, visitors, elites | `assets/domains.yaml` · `src/manifest/floor.rs` · `src/floor.rs` |
| Enemies and bosses | `assets/entities/enemies/data.yaml` · `bosses.yaml` in the same folder |
| Behaviors | `src/enemy.rs` · `src/enemy/` · `src/boss.rs` |
| Starting stats | `assets/entities/player/player.yaml` · `src/stats.rs` |
| Combat | `src/controller.rs` · `src/player/combat.rs` · `src/player/dash.rs` · `src/attack.rs` · `src/collision.rs` |
| Rewards | `src/pickup.rs` · `src/progression.rs` · `src/progression/menu.rs` · `src/progression/pick.rs` |
| Enemy, boss and floor numbers | `assets/domains.yaml` · `assets/entities/`. See [[Balance]] |
| Maps and travel | `src/map/` · `src/rendering/cinematic.rs` |
| Every color | `assets/colors.yaml` · `src/colors.rs` · `src/rendering/repaint.rs`. See [[Visual controls]] |
| The player's model and moves | `src/player/visual.rs` · `src/animation.rs` · `assets/models/player/hero.glb` |
| [[The two blades\|Blade effects]] and Rage bar | `src/rendering/daggers.rs` · `blades.rs` · `cut.rs` · `flip_ring.rs` · `smoke.rs` · `hud.rs` · `feedback.rs` in the same folder |
| Menus, letters and powers at the portal | `src/rendering/hud/menu.rs` · `letters.rs` · `pieces.rs` in the same folder · `assets/letters/` |
| Practice and HUD | `src/playground.rs` · `src/player/powers.rs` · `src/player/hud.rs` |

Check `src/manifest/mod.rs` for the active YAML files. Species behavior comes from Rust, even when an older YAML attack field says otherwise.

## Art sources

- **Color** · `assets/colors.yaml`, then `src/rendering/palette.rs`, `toon.rs` and `shaders/` in that folder.
- **Models** · `assets/models/` holds the player, enemies, garden and pillars. See [[Asset builds]].
- **Captures** · Region views use generated floors with UI hidden. A separate capture build used closer cameras, hidden props and staged encounters for portraits and action studies. Apparent sizes vary with framing.

[[Design archive]] · [[Project history]]

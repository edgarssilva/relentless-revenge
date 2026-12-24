# Player visual studies

> [!info] [[00 Start here|Game Bible]] · Short guides
> [[Character studio.canvas|Character studio]] · [[Character direction]] · [[Weapon references]]

> [!note] The model files are no longer in the project
> The game has a new hero since 24 December 2026. The Blender files, exports and scripts named here are in git, at commit `d0b9282`: `git checkout d0b9282 -- assets/models/player`

[Preferred lineup](references/preferred-lineup.png) · [Prompt for other models](prompt.md)

The [scarf rogue](scarf/README.md) follows the rightmost pullover in the supplied lineup. Compare the [pixel design](scarf/bloodthorn-ashen.png), [Blender portrait](scarf/portrait.png) and [in-game views](scarf/angles.png).

The [front-view lineup](references/front-lineup.png) explores a visible lower face, longer forearm wraps and a windswept crimson scarf across the same three outfits.

## Additional concept sheets

- Weapon studies — [Inverted palette](references/inverted-palette.png) and [Thorn & Ash variations](references/thorn-and-ash.png)
- Player studies — [Rogue archetypes](references/rogue-archetypes.png) and [Revenant variations](references/revenant-variations.png)

## Direction

The figure is roughly four and a half heads tall, counting the hair. The shoulders slope away from the neck, the sleeves bunch at the elbows and both hands rest beside the upper thighs. Keep the legs long and the sneakers planted about shoulder-width apart. Suggest breathing with a small shoulder lift and a slight dip of the chin.

Keep the lower face in deep shadow under a dark fringe. A narrow ice-blue eye casts a short, tapering streak. Group the charcoal and slate folds into broad connected shapes. The wrist wraps and exposed fingers separate the sleeves from the grips. Bloodthorn’s red channel sits on the viewer’s left in the front view, Ashen’s pale bevel on the right.

1. Hood up, zipped charcoal sweatshirt with drawstrings and divided pockets.
2. Hood down, open blue-gray hoodie over a dark tee, visible neck and tousled hair.
3. Hood down, pullover with a kangaroo pocket and a faded red scarf hanging down the chest.

## Set 02.1 — Bloodthorn and Ashen

Blender pair (`bloodthorn_ashen.blend`) · Standalone GLB (`bloodthorn_ashen.glb`) · Animated Blender rig (`rogue_set_021.blend`) · Animated GLB (`rogue_set_021.glb`)

Build from the repository root with `blender -b --python-exit-code 1 -P assets/models/player/build_rogue.py -- --set-021`. This writes the four study files above. Use `-- --scarf` for the playable rig. The weapon geometry (`set_021.py`) uses the palm as the local origin, local −Z along the grip and the same tip direction as the original fangs. The standalone objects sit side by side for inspection.

The profiles follow the upper-left pair in [Thorn & Ash](references/thorn-and-ash.png). Bloodthorn has an arched spine, hooked belly and branching facets along the red channel. Ashen has a rising point, stepped ice bevel and dark fuller. The wrapped grips curve into the guards. The small serrations merge at some camera angles, so the two main curves and contrasting bevels carry the design.

Pixel-scale references for silhouette and highlight placement include [EmblemAdept’s Pixel Blade Pack](https://emblemadept.itch.io/pixel-blade-pack-1-swords-and-daggers) and [hern12’s Fusion Daggers](https://hern12.itch.io/fusion-daggers).

The held blades roll half a turn around the palm-to-tip axis. The profile extends 25% farther beyond the guard and widens by 30% while the grip keeps its original size. The carry pose spreads the blades outward by 22 degrees and tilts them forward for clearance. See the [grip close-up](set-021-grip.png), [previous grip](set-021-old-grip.png) and [640×360 versus 1920×1080 crops](set-021-resolution.png). The latter is a density study only. The [detail study](set-021.png) and [three idle angles](set-021-idle.png) are orthographic mesh previews with approximate toon bands. The idle views use 640 pixels per 192 world units. They omit the engine’s lighting effects and post-processing.

## Earlier studies

[Compact sheet](studies.png) · [Drawing source](draw.py) · [Angular study](angular.png) · [Angular source](angular.py)

The earlier 124-pixel study used a 46-pixel hood based on the [original hood image](references/hood.png). That ratio made the body too short. Run `uv run --with pillow docs/player-concepts/draw.py` to regenerate the compact sheet. The preferred lineup is a separate supplied image.

## Gameplay scale and color

The [earlier small sheet](gameplay-studies.png) and its [drawing source](gameplay.py) are retained for comparison.

The [camera](../../../src/rendering/plugin.rs) defaults to 640×360 across 192 world units. The scarf rogue stands about 68 pixels tall at that density. The earlier sketches occupy roughly 47 pixels including outlines in 56×54 cells. Those studies use the [renderer swatches](../../../src/rendering/palette.rs). The scarf rig embeds its own three-row palette.

## User-supplied visual references

Keep these as design references outside runtime assets.

- [Face](references/face.png) and [eye light](references/eyes.png) show the asymmetric shadow, narrow gaze and tapering flare.
- [Pose](references/pose.png) shows layered wraps, exposed arms and a more active silhouette.
- [Paired colors](references/pair.png) and [curvature](references/curve.png) show the complementary graphic shapes.
- [Body proportions](references/proportions.png) and [hood](references/hood.png) document the earlier exploration of pixel spacing and shadow mass.

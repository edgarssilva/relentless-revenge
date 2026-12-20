# Player visual studies

> [!info] [[00 Start here|Game Bible]] · Short guides
> [[Character studio.canvas|Character studio]] · [[Character direction]] · [[Weapon references]]

[Preferred lineup](references/preferred-lineup.png) · [Prompt for other models](prompt.md)

Use the supplied lineup as the primary guide for anatomy, clothing and shading. All three outfits remain candidates. The game still uses the animated 3D rogue.

The [front-view lineup](references/front-lineup.png) explores a visible lower face, longer forearm wraps and a windswept crimson scarf across the same three outfits.

## Additional concept sheets

- Weapon studies — [Inverted palette](references/inverted-palette.png) and [Thorn & Ash variations](references/thorn-and-ash.png)
- Player studies — [Rogue archetypes](references/rogue-archetypes.png) and [Revenant variations](references/revenant-variations.png)

## Direction

The figure is roughly five heads tall, counting the hair. The shoulders slope away from the neck, the sleeves bunch at the elbows and both hands rest beside the upper thighs. Keep the legs long and the sneakers planted about shoulder-width apart. Suggest breathing with a small shoulder lift and a slight dip of the chin.

Keep the lower face in deep shadow under a dark fringe. A narrow ice-blue eye casts a short, tapering streak. Group the charcoal and slate folds into broad connected shapes. The wrist wraps and exposed fingers separate the sleeves from the grips. The two curved blades frame the legs, dark with a silver inset on the viewer’s left and silver with a dark inset on the right.

1. Hood up, zipped charcoal sweatshirt with drawstrings and divided pockets.
2. Hood down, open blue-gray hoodie over a dark tee, visible neck and tousled hair.
3. Hood down, pullover with a kangaroo pocket and a faded red scarf hanging down the chest.

## Earlier studies

[Compact sheet](studies.png) · [Drawing source](draw.py) · [Angular study](angular.png) · [Angular source](angular.py)

The earlier 124-pixel study used a 46-pixel hood based on the [original hood image](references/hood.png). That ratio made the body too short. Run `uv run --with pillow docs/player-concepts/draw.py` to regenerate the compact sheet. The preferred lineup is a separate supplied image.

## Gameplay scale and color

The [earlier small sheet](gameplay-studies.png) and its [drawing source](gameplay.py) are retained for comparison.

The [camera](../../src/rendering/plugin.rs) defaults to 640×360 across 192 world units. The [rogue build](../../assets/models/player/build_rogue.py) gives roughly 15 units of height. At the diagonal camera angle that projects to about 41 pixels before accounting for depth, pose and outline. The earlier sketches occupy roughly 47 pixels including outlines in 56×54 cells. Check actual framing against the model before production. In the code-drawn studies, all opaque colors come from the [renderer swatches](../../src/rendering/palette.rs). The sheet illustrates the look before scene lighting and post-processing.

## User-supplied visual references

Keep these as design references outside runtime assets.

- [Face](references/face.png) and [eye light](references/eyes.png) show the asymmetric shadow, narrow gaze and tapering flare.
- [Pose](references/pose.png) shows layered wraps, exposed arms and a more active silhouette.
- [Paired colors](references/pair.png) and [curvature](references/curve.png) show the complementary graphic shapes.
- [Body proportions](references/proportions.png) and [hood](references/hood.png) document the earlier exploration of pixel spacing and shadow mass.

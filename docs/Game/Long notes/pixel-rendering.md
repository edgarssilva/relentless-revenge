# Pixel rendering

> [!info] [[00 Start here|Game Bible]] · Short guides
> [[Art direction]] · [[Palette library]] · [[Visual controls]]

Run `cargo run -- --combat-playtest` for the repeatable Entrance encounter. F5 resets the encounter. F3 cycles 640×360, 960×540, 480×270 and 1920×1080 without changing the visible world width. F1 toggles outlines, palette mapping, contact shadows and the exit shaft. The Entrance backdrop and dust remain visible. Other floors bypass the fullscreen pass when F1 disables styling.

## Hero and blades

The hero is one model, `assets/models/player/hero.glb`, with a blade in each hand. The nodes **Red blade** and **Blue blade** sit in the fists and each blade stands up along its own Y. Press F9 to compare the grip from Blender with the camera adjustment. Smoke, ash, sparks, small lightning, the line behind a cut and the light of the blades are in `src/rendering/daggers.rs`.

The blade faces roll toward the orthographic camera about the palm-to-tip axis after animation. The wrist nodes and hit detection stay fixed. A 25° tolerance preserves small motions. Near an edge-on view the blade stays on its current face until the other side is clearly closer. Looking directly along a blade still foreshortens it.

The eye is a shader effect. After animation and transform propagation, `eye_anchor` in `src/rendering/plugin.rs` projects two points of the **Eye** node, on his left eye, into the camera basis. `shaders/eye.wesl` paints the core and tail in head units. The effect checks both source and pixel depth, turns off when the face points away and disappears with F1.

[Engine comparison](../../Archive/player-concepts/set-021-engine.png), made with the old hero, shows 960×540 with the adjustment off and on, then 640×360 and 1920×1080 with it on. The crops use a fixed heading and hidden pillars for visibility. Idle animation and enemies advance between captures.

## Character poses

F7 switches the player, all enemies and bosses together between stepped poses (default) and smooth animation independently of F1. The hero has eight poses per idle loop and eight per run cycle, and every clip already holds its poses in the file. Attacks and dashes hold selected frames from the Blender clips. The flip holds the skeleton and body rotation together, with shorter holds around the apex. The torso follows a continuous jump arc. The first active tick always starts at frame 20.

Enemy breathing, strides, wingbeats and attack poses use the cadences in `src/animation.rs`. Movement, aiming, collision, warnings and camera tracking continue at their usual rates. To compare the two modes, toggle F7 while walking, then try the full combo and a dash in each mode.

The exit starts as an unlit seal carved into the paving. After the last enemy or boss falls, the inlays light up and the center retracts over 0.65 seconds. Only then can standing in the opening start the 1.5-second descent countdown. The final floor and the combat sandbox have no portal.

F8 cycles through the rune seal, vortex and rift for the current session. Each uses the same circular trigger and a 12 fps animation. The seal is the default. The exit shader projects the opening onto the flat stone around the last room’s center, which lets the deck drop during the plunge while the rim stays in place. The seal and vortex share a recessed brick shaft. The shader traces the view ray to its inner wall, so more masonry comes into view as the camera drops. Chips and branching cracks stay fixed to the floor. The Keep uses slate and pale stone, the Choir adds ripples, the Kiln adds fissures and the Crown adds orbiting stars.

The camera makes one full orbit from the start of the hold through recovery. Walking away during the hold unwinds it. The arm rises during the playable hold as intermittent arcs jump from the player to individual runes. Once charged, the seal contracts and the player holds the downward strike through free fall. The Channel clip hands off to the kneeling pose in Flip at impact. The renderer snaps the camera position and actor pivots on the rotated pixel grid. The player stays visible as the old floor disappears from the bottom up and the next floor rises into view.

The portal previews the next floor’s resident palette. At biome boundaries, nearby paving picks up damp teal glints, charred fissures or violet flecks. These marks brighten when the seal opens. Travel after charging takes 3.65 seconds for a regular dither and 4.7 seconds for a biome descent through the themed shaft. The player holds a kneeling pose for about 0.7 or 0.9 seconds respectively. The lens eases back to its gameplay scale through recovery. Enter skips the shot. Boss introductions still play separately. Tune both profiles in `TransitionSettings` in `src/rendering/cinematic.rs`.

The descent scrolls a distant layer behind the player at a slower speed than the rising particles. Regular wipes keep the departing biome’s skyline, ripples, lava channels or star field. Biome changes show the destination through the shaft arches. Both use a screen-space clock that crosses zero at the map swap so the pattern stays continuous when the camera moves to the new spawn.

Landing discharges six traveling arcs across the paving over 0.92 seconds. Both channel and impact strokes are projected again across the water plane using the same stepped displacement as reflected scenery. Their light joins the banded lighting pass.

## Player lightning

Lightning belongs to the blue blade, see [[The two blades]]. F4 cycles through reactive, sustained and off. Reactive is the default and shows arcs on his body only in Revenge, at half intensity. Sustained keeps them visible all the time. F1 disables the entire effect along with the rest of the pixel styling. The aura has no effect on damage or movement.

One bolt rises while the other strikes a walkable spot near the player. The contact stays fixed for 0.30 seconds while the bolt changes shape. It follows the slab during ground shockwaves. A brief flash and sparks mark the impact. If no suitable spot exists, both bolts rise.

The animation follows the snapped model's feet. In `src/rendering/shaders/electricity.wesl`, the same segments drive the violet stroke, local light falloff and a broken reflection on the floor. The depth test hides strokes behind nearer geometry. Lighting uses the visible surface normal and distance to each segment, without casting additional shadows. The reflection assumes a flat floor at the map height.

## Blade effects

Each effect takes its color from the blade that made it. All of them turn violet in Revenge.

| Effect | Code | Notes |
| --- | --- | --- |
| Cuts | `cut.rs`, `daggers.rs`, `smear.wesl` | One shape from the blade to the edge of the hit area. Colors are `smear` in `red_blade`, `blue_blade` and `both_blades` of `assets/colors.yaml`. The third cut uses red and blue together |
| Flip ring | `BrushRing` in `flip_ring.rs`, `ring.wesl` | A dry brush ring that runs outward and breaks up |
| Dash smoke | `smoke.rs`, `streak.wesl` | One stroke from where he stood to where he is. It hangs 4 units behind him and fades in 0.30 seconds |
| Mist under the Rage bar | `feedback.rs`, `canvas.wesl` | `PixelCanvas::bars` holds the end of the red side, the start of the blue side and whether Revenge is on |

The screen border leaves the top to the mist of the bar and curls into the upper corners.

## Pixel lights

Attach `crate::rendering::lights::PixelLight` to an entity with a transform, or to a child positioned at a flame or spark. Set `color` in linear RGB, `radius` in world units and `intensity` between zero and one. Animate intensity on the component. A hidden parent suppresses the light when the child inherits visibility.

The camera selects up to 16 lights. Combat effects come first, followed by stationary props and then ambient particles. An unmarked light illuminates the existing mesh. Add an `Emitter` to draw a luminous sprite as well. Keep its numeric values aligned with `pixel_lights.wesl`.

| Region | Light sources |
| --- | --- |
| Fallen Keep | Flickering torches with rising sparks and groups of three candles |
| Drowned Choir | Teal mushrooms with drifting spores, candles, fireflies over the paving and reservoir |
| Kiln | Orange embers rising from hot fissures |
| Inverted Crown | Violet stars spiraling up from rifts |

`src/map/lamps.rs` chooses ledges away from pillars and rubble. The props have no colliders. `src/rendering/lights.rs` samples the broad stone noise once when a floor spawns. Keep those noise seeds and scales aligned with `stone_surface.wesl` when changing the Kiln or Crown. Particle movement and pulse advance at 12 steps per second. Flying Eye and boss bolts carry red light. The player's flip landing flashes blue for the lifetime of the circular strike.

The shader checks emitters against scene depth. These lights do not cast shadows. Surface lighting, halos, water glints, the exit shaft and lightning contribute to one linear RGB total before banding. A brighter overlap advances to the next band. The strongest channel sets brightness so the other channels retain the mixture of light colors.

Tune the shared controls in `shaders/pixel_lights.wesl`. `LIGHT_BANDS` sets eight lit steps above darkness. `LIGHT_CEILING` caps the contribution, `FALLOFF` shapes both surface and halo attenuation, and `REFLECTION_GAIN` scales reflected light before accumulation. The light bands have hard edges. Entrance arches and pillars use five opacity steps above transparent to fade into the haze. The descent wipe still uses ordered dithering.

The final pass matches affected pixels to the 48 material colors plus 20 extra lighting swatches. Unlit pixels keep their original shading. Directional lighting keeps its three material tones, and the water still uses continuous depth for transparency and refraction.

Water mirrors the emitter across the local surface height. The same wave displacement used for scenery splits the glint into short horizontal strokes. Tune each liquid's reflection strength in `shaders/liquid.wesl`. F1 toggles both.

## Water and other flat liquids

The Drowned Choir has two water levels. Shallow pools cover more paving with each descent. The reservoir rises from 14 to 9 world units below the arena, partly hiding the arches. The last two footfalls emit expanding rings where the player steps in a pool. Water is visual only.

In `src/rendering/shaders/liquid.wesl`, `choir_water` chooses the level, pool boundary, foam and footfalls. To add another liquid, supply a world-space surface point and height, the thickness to the visible object underneath, its shaded color a `Liquid` and a pointer to a zeroed RGB variable to `liquid_surface`. Pass the reflected light returned through that pointer into the shared lighting total. Choose deep, tint and crest colors, RGB transmission, absorption per world unit and reflectivity. A high absorption hides the bottom quickly. Use a separate mask for the new liquid's placement.

The orthographic camera makes reflections a search up a screen column. The shader visits each source row in order and projects its height onto a single reflected row. It fills small gaps between adjacent samples on steep surfaces and fades distant hits. Reflections use a smaller horizontal wave offset than refraction so silhouettes stay together. Only visible geometry can reflect. Refraction rejects samples above the waterline to avoid dragging nearby silhouettes into the pool. Check a pillar, the player's feet and an exposed edge at all four F3 resolutions when tuning.

Technique references include [Lettier’s screen-space reflection guide](https://lettier.github.io/3d-game-shaders-for-beginners/screen-space-reflection.html) and [Catlike Coding on depth, fog and refraction](https://catlikecoding.com/unity/tutorials/flow/looking-through-water/).

## Where to tune the look

- `src/rendering/plugin.rs` sets the camera, resolutions, edge sensitivity and lighting strengths. The guard band includes two texels for the widest taps and one for the fractional camera crop.
- `shaders/toon.wesl` chooses the light band. `stone_surface.wesl` shares brick damage and weathering across rooms, bridges and walls. F2 marks bridge tiles with violet grid lines and room tiles with cyan lines.
- In `stone_surface.wesl`, `BRICK_RELIEF` controls the apparent height of the bevel. It appears in short patches along worn joints and chipped corners. Raise `RELIEF_THRESHOLD` to leave more of the original broken lines untouched. The mask uses world coordinates so neighbouring bricks share the same patch. Its slope tilts the shading normal toward or away from the directional light, then selects a palette band. The mesh and prepass normals stay unchanged so water, outlines and collision still follow the underlying tiles.
- `SpawnMix::kiln_heat` previews the Kiln two floors before its configured start. The same value drives the water-to-lava backdrop and the spread of basalt. The shader samples patches about two tiles wide in world space, then varies the boundary by brick. The glow changes over time while the cracks stay fixed. These surfaces have no effect on movement or damage.
- `shaders/inverted_crown.wesl` anchors the eclipse, stars, hanging towers and rising rain to the player spawn. Each layer scrolls at a different speed on a 640-wide pixel grid. `stone_weathering` spreads the same palette across the paving and walls from floor 16 until every brick has turned on floor 20. In the strongest patches, `star_rift` reveals drifting stars under a chipped rim. The opening stays fixed to the masonry while the stars and suspended fragments move in pixel steps. The rifts remain walkable.
- `shaders/outlines.wesl` draws ink on the farther side of a silhouette. The player gets a directional cool rim. Regular enemies get dark ink, elites get amber and bosses get violet. Crimson takes priority during attack telegraphs. Add the optional `Elite` component to an enemy owner to enable its accent.
- `shaders/ambient_occlusion.wesl` tests four points against the local tangent plane. Occlusion and edge shading share one palette step.
- `shaders/entrance_ruins.wesl` draws the Entrance behind empty depth pixels. `belfry` sets the bell’s scale and position for floors 1–5. The skyline, bell and fog use a 640-wide reference frame so F3 changes pixel density without changing their framing.
- `contact_shadows.rs` places enemy and boss decals. `shaders/shadow_decal.wesl` clips them against the floor. The player's contact and cast shapes live in `shaders/contact_shadows.wesl`.

Shader paths above are relative to `src/rendering/`. The shaders are embedded, so rebuild after editing.

## Buffer contracts

The **Rogue palette** material uses a 25×3 sRGB texture. `repaint.rs` makes three of them from `assets/colors.yaml`: his body and one for each dagger. The one inside the model is only for Blender. A face’s U coordinate selects a column. `toon.wesl` reads the shadow, body or light row with an unfiltered texel load. For player geometry, the lowest red bit in the normal prepass flags a UV-mapped mesh and the other nine bits store normal X. This lets the post-process preserve the painted colors while still adding outlines and scene effects.

The RGB10A2 normal prepass uses alpha values 0–3 for stone, player, enemy and generic geometry. For enemies the lowest three bits of each RGB channel carry a mesh tag. Red holds the attack, boss and elite flags. Green and blue hold the six-bit owner ID. All primitives on an actor share the same tag. IDs are local to one frame and wrap after 64 owners. Keep the encoder in `toon_prepass.wesl` and decoder in `outlines.wesl` in sync.

The palette uniform holds precomputed adjacent indices and a packed lookup for authored sRGB colors. A lookup miss falls back to OKLab. When two swatches of `assets/colors.yaml` share a slot, `colors.rs` moves the second by a step too small to see. Keep `lookup_slot` there and the key in `palette.wesl` in sync.

Shaders ask for the other colors by name from `super::colors`. That file is written by `shader_module` in `colors.rs` and replaced when the colors change.

## Visual checks

Check a slow pan, a floor edge, an overlapping pack and an airborne enemy at each resolution. Watch for moving seams on flat stone, ink through a nearer pillar, shadows spilling into empty space and attack rims disappearing during hit flashes. Check the boss during windup and recovery. Confirm F1 preserves the Entrance background and removes the accents on other floors.

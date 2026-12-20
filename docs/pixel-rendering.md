# Pixel rendering

> [!info] [[00 Start here|Game Bible]] · Short guides
> [[Art direction]] · [[Palette library]] · [[Visual controls]]

Run `cargo run -- --combat-playtest` for the repeatable Entrance encounter. F5 resets the encounter. F3 cycles 640×360, 960×540, 480×270 and 1920×1080 without changing the visible world width. F1 toggles outlines, palette mapping, contact shadows and the exit shaft. The Entrance backdrop and dust remain visible. Other floors bypass the fullscreen pass when F1 disables styling.

## Character poses

F7 switches the player, all enemies and bosses together between stepped poses (default) and smooth animation independently of F1. The rogue uses 20 poses per idle loop and eight per walk cycle. Attacks and dashes hold selected frames from the Blender clips. The flip holds the skeleton and body rotation together, with shorter holds around the apex. The torso follows a continuous jump arc. The first active tick always starts at frame 20.

Enemy breathing, strides, wingbeats and attack poses use the cadences in `src/animation.rs`. Movement, aiming, collision, warnings and camera tracking continue at their usual rates. To compare the two modes, toggle F7 while walking, then try the full combo and a dash in each mode.

## Player lightning

F4 cycles through reactive, sustained and off. Reactive is the default. It gives the player a short discharge every 3.2 seconds and full intensity during dashes and Revenge. Sustained keeps the arcs visible between actions. F1 disables the entire effect along with the rest of the pixel styling. The aura has no effect on damage or movement.

One bolt rises while the other strikes a walkable spot near the player. The contact stays fixed for 0.30 seconds while the bolt changes shape. It follows the slab during ground shockwaves. A brief flash and sparks mark the impact. If no suitable spot exists, both bolts rise.

The animation follows the snapped model's feet. In `src/rendering/shaders/electricity.wesl`, the same segments drive the white-blue stroke, local light falloff and a broken reflection on the floor. The depth test hides strokes behind nearer geometry. Lighting uses the visible surface normal and distance to each segment, without casting additional shadows. The reflection assumes a flat floor at the map height.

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

The shader draws small stepped halos, checks the emitter against scene depth and lights nearby surfaces in bands. These lights do not cast shadows.

Water mirrors the emitter across the local surface height. The same wave displacement used for scenery splits the glint into short horizontal strokes. Tune dry lighting in `shaders/pixel_lights.wesl` and the liquid's reflection strength in `shaders/liquid.wesl`. F1 toggles both.

## Water and other flat liquids

The Drowned Choir has two water levels. Shallow pools cover more paving with each descent. The reservoir rises from 14 to 9 world units below the arena, partly hiding the arches. The last two footfalls emit expanding rings where the player steps in a pool. Water is visual only.

In `src/rendering/shaders/liquid.wesl`, `choir_water` chooses the level, pool boundary, foam and footfalls. To add another liquid, supply a world-space surface point and height, the thickness to the visible object underneath, its shaded color and a `Liquid` to `liquid_surface`. Choose deep, tint and crest colors, RGB transmission, absorption per world unit and reflectivity. A high absorption hides the bottom quickly. Use a separate mask for the new liquid's placement.

The orthographic camera makes reflections a search up a screen column. The shader compares the sample height against the mirrored ray and fades distant hits. Only visible geometry can reflect. Refraction rejects samples above the waterline to avoid dragging nearby silhouettes into the pool. Check a pillar, the player's feet and an exposed edge at all four F3 resolutions when tuning.

Technique references include [Lettier’s screen-space reflection guide](https://lettier.github.io/3d-game-shaders-for-beginners/screen-space-reflection.html) and [Catlike Coding on depth, fog and refraction](https://catlikecoding.com/unity/tutorials/flow/looking-through-water/).

## Where to tune the look

- `src/rendering/plugin.rs` sets the camera, resolutions, edge sensitivity and lighting strengths. The guard band includes two texels for the widest taps and one for the fractional camera crop.
- `shaders/toon.wesl` chooses the light band. `stone_surface.wesl` shares brick damage and weathering across paving and walls.
- In `stone_surface.wesl`, `BRICK_RELIEF` controls the apparent height of the bevel. It appears in short patches along worn joints and chipped corners. Raise `RELIEF_THRESHOLD` to leave more of the original broken lines untouched. The mask uses world coordinates so neighbouring bricks share the same patch. Its slope tilts the shading normal toward or away from the directional light, then selects a palette band. The mesh and prepass normals stay unchanged so water, outlines and collision still follow the underlying tiles.
- `SpawnMix::kiln_heat` previews the Kiln two floors before its configured start. The same value drives the water-to-lava backdrop and the spread of basalt. The shader samples patches about two tiles wide in world space, then varies the boundary by brick. The glow changes over time while the cracks stay fixed. These surfaces have no effect on movement or damage.
- `shaders/inverted_crown.wesl` anchors the eclipse, stars, hanging towers and rising rain to the player spawn. Each layer scrolls at a different speed on a 640-wide pixel grid. Bridges start violet. `stone_weathering` spreads the same palette across the paving and walls from floor 16 until every brick has turned on floor 20. In the strongest patches, `star_rift` reveals drifting stars under a chipped rim. The opening stays fixed to the masonry while the stars and suspended fragments move in pixel steps. The rifts remain walkable.
- `shaders/outlines.wesl` draws ink on the farther side of a silhouette. The player gets a directional cool rim. Regular enemies get dark ink, elites get amber and bosses get violet. Crimson takes priority during attack telegraphs. Add the optional `Elite` component to an enemy owner to enable its accent.
- `shaders/ambient_occlusion.wesl` tests four points against the local tangent plane. Occlusion and edge shading share one palette step.
- `shaders/entrance_ruins.wesl` draws the Entrance behind empty depth pixels. `belfry` sets the bell’s scale and position for floors 1–5. The skyline, bell and fog use a 640-wide reference frame so F3 changes pixel density without changing their framing.
- `contact_shadows.rs` places enemy and boss decals. `shaders/shadow_decal.wesl` clips them against the floor. The player's contact and cast shapes live in `shaders/contact_shadows.wesl`.

Shader paths above are relative to `src/rendering/`. The shaders are embedded, so rebuild after editing.

## Buffer contracts

The RGB10A2 normal prepass uses alpha values 0–3 for stone, player, enemy and generic geometry. For enemies the lowest three bits of each RGB channel carry a mesh tag. Red holds the attack, boss and elite flags. Green and blue hold the six-bit owner ID. All primitives on an actor share the same tag. IDs are local to one frame and wrap after 64 owners. Keep the encoder in `toon_prepass.wesl` and decoder in `outlines.wesl` in sync.

The palette uniform holds precomputed adjacent indices and a packed lookup for authored sRGB colors. A lookup miss falls back to OKLab. After changing swatches, run `cargo test rendering::palette` to check for collisions. Update the hash in both Rust and WESL if needed.

## Visual checks

Check a slow pan, a floor edge, an overlapping pack and an airborne enemy at each resolution. Watch for moving seams on flat stone, ink through a nearer pillar, shadows spilling into empty space and attack rims disappearing during hit flashes. Check the boss during windup and recovery. Confirm F1 preserves the Entrance background and removes the accents on other floors.

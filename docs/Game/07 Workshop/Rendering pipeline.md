[[00 Start here|Home]]  /  [[Source map]]    #reference

# Rendering pipeline

![[Game/Media/Places/Drowned Choir view.png|550]]

## How the frame gets its look

| Layer | What to look for |
| --- | --- |
| Camera | The view spans 192 units. The camera and actor pivots snap to the pixel grid. A small crop absorbs fractional movement |
| Materials | Directional light selects a [[Toon ramps\|three-tone ramp]]. Worn brick edges change the shading while the floor stays flat |
| Depth | Contact shadows ground the actors. Outlines sit on the far side of the silhouette. [[Combat feedback\|Crimson attack tells]] override rank colors |
| Water | The [[Drowned Choir]] reflects visible objects. Refraction rejects samples above the surface so nearby figures stay clear |
| Light | Up to 16 local lights, with attacks first, props second and particles last. The combined light uses eight brightness steps above darkness |
| Palette | The lighting pass can use all [[Palette library\|68 swatches]]. Unlit pixels keep their material shading |

## When changing the look

- **Swatches** · Edit `src/rendering/palette.rs` and run `cargo test rendering::palette`.
- **Silhouettes** · Keep the flags and six-bit owner ID in `toon_prepass.wesl` and `outlines.wesl` aligned.
- **Review** · Rebuild embedded shaders. Use [[Visual controls|F1 and F3]] to compare a slow pan, a crowded fight and a pillar in water.

[[Art direction]] · [[Regional palettes]] · [[pixel-rendering|Detailed shader notes]]

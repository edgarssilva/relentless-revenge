# Scarf rogue

The playable rogue wears the pullover from the [right side of the lineup](../references/preferred-lineup.png). The long legs, small sneakers and lowered hands keep the knives clear of the body. The scarf and wrist wraps separate the dark clothing from the floor.

[Pixel study](bloodthorn-ashen.png) · [Blender portrait](portrait.png) · [Arena with HUD](arena.png) · [Walk, dash and combo](gameplay.mp4)

The [proportion study](proportions/README.md) compares eight alternative silhouettes in 2D. The [outfit and blade study](outfits/README.md) explores new costumes, colors and larger daggers based on A and D. The playable rig below is unchanged.

![Front and back views of the pixel study, Blender model and both game resolutions](comparison.png)

The [angle sheet](angles.png) shows four headings at 640×360 on the top row and 1920×1080 on the bottom row, with the same camera. Both rows use nearest-neighbor enlargement. In the [turnaround](turntable.webp), the earlier model is on the left and the scarf rogue is on the right.

## In the game

Run `cargo run -- --playground` from the repository root. Press **H** to hide the practice controls. **F3** changes pixel density, **F7** changes animation cadence and **F9** toggles the blade roll. **F6** grants the flip finisher and **C** repeats attacks.

The arena image comes from the game window. The turnaround, angle sheet and movie use the same Bevy renderer with a fixed clock and no HUD. The movie is a 320×180 crop of the 640×360 camera enlarged four times. It runs at 60 fps.

## In Blender

Open [scarf_rogue.blend](../../../../assets/models/player/scarf_rogue.blend) and press **F12** for the three-band portrait. Idle is active when the scene opens. Each animated joint has matching NLA tracks for Idle, Walk, Slash, Return, Cross, Flip, Dash and Channel. The game adds the flip’s travel and rotation.

To regenerate the Blender file and [game export](../../../../assets/models/player/scarf_rogue.glb), run the following command from the repository root. It overwrites both scarf files. Save manual edits separately.

```sh
blender -b --factory-startup --python-exit-code 1 -P assets/models/player/build_rogue.py -- --scarf
```

Run the [export check](../../../../assets/models/player/check_scarf.py) after changing the rig. It imports the GLB into a fresh session, checks the eye anchor, palette, grip pivots and clip lengths, then samples foot contact and blade clearance across all eight clips. The game adds the flip arc after these local poses.

```sh
blender -b --factory-startup --python-exit-code 1 -P assets/models/player/check_scarf.py
```

- [build_rogue.py](../../../../assets/models/player/build_rogue.py) builds the animation tracks and plants the support foot. The scarf rig scales from the soles, leaving collision, reach and attack timings unchanged.
- [scarf_rogue.py](../../../../assets/models/player/scarf_rogue.py) builds the outfit, hands and portrait shader. Each surface uses a column of the packed **Rogue palette**. The directional light selects one of three rows.
- [set_021.py](../../../../assets/models/player/set_021.py) supplies Bloodthorn and Ashen. Each blade has a pivot under its fist. Keep **Right fang** as the channeling hand and **Fringe** as the eye anchor.
- [eye.wesl](../../../../src/rendering/shaders/eye.wesl) defines the game eye’s core, halo and tip in linear RGB. A plain GLB viewer shows the shadowed face. Blender approximates the eye with a separate material override on the portrait view layer.

## Design passes

The [first sheet](target.png) established the silhouette and grouped the fabric into large shadow and highlight shapes. The [second sheet](bloodthorn-ashen.png) replaced the simple knives with the red and ice pair. See the [art prompts](art-prompts.md).

The fitting passes compared rendered silhouettes, widths and color regions against the front and back studies. After adjusting the stance and the blade angles, the final pass enlarged the figure by about 29% over the initial scarf model. It stands about 68 pixels tall at the default resolution. The new scale leaves room for the overlapping wraps, pocket seams, gathered cuffs and sharpened bevels. In profile the far knife can pass behind the body. The 3D scarf also changes sides on screen as the character turns.

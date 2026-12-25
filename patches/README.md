`wgpu-hal` is version 30.0.2 with one change: the fix from https://github.com/gfx-rs/wgpu/pull/10264.

Without it the game crashes in its first seconds on phones with a Mali chip, such as the Pixel 9
(`unreachable code` at `vulkan/descriptor.rs:208`).

Remove this folder and `[patch.crates-io]` in `Cargo.toml` once Bevy uses wgpu 31, or a 30.x that has
https://github.com/gfx-rs/wgpu/pull/11397.

`bevy_render` is version 0.20.1 with one change in `src/renderer/render_context.rs`: on Android it
finishes its command encoders one after the other. In parallel, a Pixel 9 sometimes shows black boxes
for one frame where the hit sparks or the swoosh are. Reported with the same cure on two other phones:
https://github.com/bevyengine/bevy/issues/26836. Nothing changes on a PC.

Remove it once Bevy has a fix for that issue.

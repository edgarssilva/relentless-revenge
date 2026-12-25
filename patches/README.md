`wgpu-hal` is version 30.0.2 with one change: the fix from https://github.com/gfx-rs/wgpu/pull/10264.

Without it the game crashes in its first seconds on phones with a Mali chip, such as the Pixel 9
(`unreachable code` at `vulkan/descriptor.rs:208`).

Remove this folder and `[patch.crates-io]` in `Cargo.toml` once Bevy uses wgpu 31, or a 30.x that has
https://github.com/gfx-rs/wgpu/pull/11397.

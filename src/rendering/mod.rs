mod canvas;
mod palette;
mod pipeline;
pub mod plugin;
mod toon;

pub(crate) use canvas::PixelSnappedVisual;
pub(crate) use palette::ToonRamp;
pub(crate) use toon::{toon_material, ToonMaterial, KEY_LIGHT_POSITION};

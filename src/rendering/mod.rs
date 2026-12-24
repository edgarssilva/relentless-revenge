pub(crate) mod blades;
mod canvas;
pub(crate) mod cape;
pub(crate) mod cinematic;
mod contact_shadows;
pub(crate) mod daggers;
pub(crate) mod feedback;
mod health_bars;
mod hud;
pub(crate) mod impact;
pub(crate) mod lights;
mod orb;
mod palette;
mod pipeline;
pub mod plugin;
pub(crate) mod repaint;
mod smoke;
pub(crate) mod swoosh;
mod toon;

pub(crate) use canvas::PixelSnappedVisual;
pub(crate) use orb::{Orb, OrbLooks};
#[cfg(test)]
pub(crate) use orb::no_looks;
pub(crate) use palette::ToonRamp;
pub(crate) use toon::{
    actor_material, dagger_material, enemy_material, stone_material, toon_material, ActorOutline, ToonMaterial, KEY_LIGHT_POSITION,
};

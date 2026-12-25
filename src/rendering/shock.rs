//! When Revenge breaks out of him, a wave pushes the picture outward. `shock.wesl` draws it, and
//! the stones of the floor rise under it, see `map::shockwave`.
use bevy::prelude::*;

use super::{pipeline::PixelPostProcessSettings, plugin::PixelWorldCamera};
use crate::{
    map::shockwave::{front, REVENGE_LONG, REVENGE_REACH},
    player::Player,
    stats::Revenge,
};

#[derive(Default)]
pub(super) struct Shock {
    raged: bool,
    at: Vec2,
    age: f32,
}

pub(super) fn break_out(
    time: Res<Time>,
    player: Query<(&Transform, &Revenge), With<Player>>,
    mut camera: Query<&mut PixelPostProcessSettings, With<PixelWorldCamera>>,
    mut shock: Local<Shock>,
) {
    let Ok(mut style) = camera.single_mut() else {
        return;
    };
    shock.age += time.delta_secs();
    if let Ok((at, rage)) = player.single() {
        if rage.active && !shock.raged {
            (shock.at, shock.age) = (at.translation.xy(), 0.);
        }
        shock.raged = rage.active;
    } else {
        *shock = Shock { age: REVENGE_LONG, ..default() };
    }
    let progress = shock.age / REVENGE_LONG;
    let wanted = if shock.raged && progress < 1. {
        shock.at.extend(front(progress, REVENGE_REACH)).extend(1. - progress * progress)
    } else {
        Vec4::ZERO
    };
    if style.shock != wanted {
        style.shock = wanted;
    }
}

pub mod direction;
pub mod easing;

use bevy::prelude::*;

use crate::GameState;

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            easing::ease_to_position
                .after(crate::controller::dash_ability)
                .after(crate::rendering::cinematic::on_spawn)
                .run_if(crate::rendering::cinematic::playing)
                .run_if(in_state(GameState::InGame)),
        );
    }
}

pub const ISO_VEC: Vec2 = Vec2::new(1.0, 1.0);

pub fn iso_mul(v: Vec2) -> Vec2 {
    Vec2::new(
        v.x * ISO_VEC.x - v.y * ISO_VEC.y,
        v.x * ISO_VEC.y + v.y * ISO_VEC.x,
    )
}

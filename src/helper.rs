use crate::movement::movement::Follow;
use crate::player::{combat::PlayerCombat, Player};
use crate::stats::Damage;
use bevy::camera::Projection;
use bevy::input::ButtonInput;
use bevy::prelude::{
    Camera, Component, KeyCode, Query, Res, Resource, Time, Transform, Vec2, Vec3, With, Without,
};

#[derive(Component)]
pub struct Parallax;

#[derive(Component, Default)]
pub struct Shake {
    damage: f32,
    age: f32,
}

impl Shake {
    // One basic dagger hit weighs 30. Cap the kick at six hits.
    const MAX_DAMAGE: f32 = 180.0;

    /// The same hit kicks the same at every level. His damage grows a lot in a run.
    pub fn weigh(lost: u32, basic_hit: Option<&Damage>) -> u32 {
        basic_hit.map_or(lost, |hit| lost * 30 / hit.amount.max(1))
    }

    pub fn add_damage(&mut self, lost: u32, level: i32) {
        // Ramp from one third strength to the original response at the flip unlock.
        let progress =
            ((level as f32 - 1.0) / (PlayerCombat::FINISHER_LEVEL - 1) as f32).clamp(0.0, 1.0);
        let scale = (1.0 + 2.0 * progress) / 3.0;
        self.damage = (self.damage + lost as f32 * scale).min(Self::MAX_DAMAGE);
    }

    pub fn land_flip(&mut self) {
        self.damage = (self.damage + 45.0).min(Self::MAX_DAMAGE);
        self.age = 0.0;
    }

    pub fn offset(&self) -> Vec2 {
        if self.damage == 0.0 {
            return Vec2::ZERO;
        }

        // Start with an immediate kick, then oscillate in the camera plane.
        let phase = self.age * std::f32::consts::TAU;
        let direction = Vec2::new((phase * 17.0).cos(), (phase * 23.0).sin() * 0.7);
        direction * (1.5 * self.damage / Self::MAX_DAMAGE)
    }

    pub fn advance(&mut self, dt: f32) {
        // Exponential decay with a cutoff gives light hits a shorter tail.
        self.damage = ((self.damage + 30.0) * (-8.0 * dt).exp() - 30.0).max(0.0);
        self.age = if self.damage == 0.0 {
            0.0
        } else {
            self.age + dt
        };
    }
}

#[derive(Component)]
pub struct IsometricCameraFollow {
    pub offset: Vec3,
    pub smoothness: f32,
}

//Helper camera controller
pub fn helper_camera_controller(
    mut query: Query<(&mut Projection, &mut Transform), With<Follow>>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
) {
    if let Ok((mut projection, mut transform)) = query.single_mut() {
        if keys.pressed(KeyCode::ArrowUp) {
            transform.translation.y += 150.0 * time.delta_secs();
        }
        if keys.pressed(KeyCode::ArrowLeft) {
            transform.translation.x -= 150.0 * time.delta_secs();
        }
        if keys.pressed(KeyCode::ArrowDown) {
            transform.translation.y -= 150.0 * time.delta_secs();
        }
        if keys.pressed(KeyCode::ArrowRight) {
            transform.translation.x += 150.0 * time.delta_secs();
        }

        if let Projection::Orthographic(ortho_projection) = projection.as_mut() {
            if keys.pressed(KeyCode::KeyZ) {
                ortho_projection.scale -= 1. * time.delta_secs();
            }
            if keys.pressed(KeyCode::KeyX) {
                ortho_projection.scale += 1. * time.delta_secs();
            }
        }
    }
}

pub fn follow_player_camera(
    mut camera_query: Query<
        (&mut Transform, &IsometricCameraFollow),
        (With<Camera>, Without<Player>),
    >,
    player_query: Query<&Transform, With<Player>>,
    time: Res<Time>,
) {
    let Ok(player_transform) = player_query.single() else {
        return;
    };

    for (mut camera_transform, follow) in camera_query.iter_mut() {
        let target_pos = player_transform.translation + follow.offset;
        let lerp_factor = (follow.smoothness * time.delta_secs()).clamp(0.0, 1.0);
        camera_transform.translation = camera_transform.translation.lerp(target_pos, lerp_factor);
    }
}

#[derive(Resource)]
pub struct KeyMaps {
    pub walk_up: KeyCode,
    pub walk_left: KeyCode,
    pub walk_down: KeyCode,
    pub walk_right: KeyCode,
    pub attack: KeyCode,
    pub dash: KeyCode,
}

impl Default for KeyMaps {
    fn default() -> Self {
        KeyMaps {
            walk_up: KeyCode::KeyW,
            walk_left: KeyCode::KeyA,
            walk_down: KeyCode::KeyS,
            walk_right: KeyCode::KeyD,
            attack: KeyCode::KeyJ,
            dash: KeyCode::Space,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damage_shake_ramps_up_to_the_original_strength() {
        let kick = |level| {
            let mut shake = Shake::default();
            shake.add_damage(30, level);
            shake.offset().length()
        };
        assert!(kick(1) < kick(3) && kick(3) < kick(6));
        assert_eq!(kick(6), 0.25);
        assert_eq!(kick(12), kick(6));
    }

    #[test]
    fn shake_stacks_caps_and_settles() {
        let mut shake = Shake::default();
        assert_eq!(shake.offset(), Vec2::ZERO);
        shake.add_damage(30, 6);
        let regular = shake.offset().length();
        assert!(regular > 0.0);
        shake.add_damage(30, 6);
        assert_eq!(shake.offset().length(), regular * 2.0);
        shake.add_damage(u32::MAX, 6);
        assert_eq!(shake.offset().length(), 1.5);
        shake.advance(0.25);
        assert_eq!(shake.offset(), Vec2::ZERO);
        shake.add_damage(30, 6);
        assert_eq!(shake.offset().length(), regular);
        shake.advance(0.1);
        assert_eq!(shake.offset(), Vec2::ZERO);
    }
}

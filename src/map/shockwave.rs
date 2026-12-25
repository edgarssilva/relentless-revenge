use bevy::prelude::*;

use crate::{attack::CircularStrike, floor::GenerateFloorMessage, player::Player, stats::Revenge};

use super::generation::{GroundPatch, TileMarker, TILE_SIZE};

const DURATION: f32 = 0.5;
/// How far the wave runs when Revenge breaks out of him.
pub(crate) const REVENGE_REACH: f32 = 62.0;
pub(crate) const REVENGE_LONG: f32 = 0.62;
const WIDTH: f32 = 12.0;
const START_FRONT: f32 = 5.0;
const LIFT_STEP: f32 = 0.275;
const LIFT_STEPS: f32 = 5.0;

#[derive(Message)]
pub(crate) struct Landing {
    pub heavy: bool,
}

pub(crate) struct GroundShockwave {
    origin: Vec2,
    elapsed: f32,
    long: f32,
    reach: f32,
}

pub(crate) fn update_ground_shockwave(
    time: Res<Time>,
    mut floor_changes: MessageReader<GenerateFloorMessage>,
    mut landings: MessageReader<Landing>,
    strikes: Query<(&ChildOf, &CircularStrike), Added<CircularStrike>>,
    players: Query<&Transform, With<Player>>,
    rage: Query<(&Transform, &Revenge), With<Player>>,
    mut raged: Local<bool>,
    tiles: Query<&Transform, With<TileMarker>>,
    mut patches: Query<
        (&ChildOf, &mut Transform),
        (With<GroundPatch>, Without<Player>, Without<TileMarker>),
    >,
    mut wave: Local<Option<GroundShockwave>>,
) {
    if floor_changes.read().last().is_some() {
        *wave = None;
    }

    if let Some(wave) = wave.as_mut() {
        wave.elapsed += time.delta_secs();
    }
    if let Some(landing) = landings.read().last() {
        if let Ok(player) = players.single() {
            *wave = Some(GroundShockwave {
                origin: player.translation.truncate(),
                elapsed: 0.0,
                long: DURATION,
                reach: TILE_SIZE * if landing.heavy { 2.6 } else { 1.7 },
            });
        }
    }
    for (parent, strike) in &strikes {
        if let Ok(player) = players.get(parent.parent()) {
            *wave = Some(GroundShockwave {
                origin: player.translation.truncate(),
                elapsed: 0.0,
                long: DURATION,
                reach: strike.0 + TILE_SIZE,
            });
        }
    }

    if let Ok((player, rage)) = rage.single() {
        if rage.active && !*raged {
            *wave = Some(GroundShockwave {
                origin: player.translation.truncate(),
                elapsed: 0.0,
                long: REVENGE_LONG,
                reach: REVENGE_REACH,
            });
        }
        *raged = rage.active;
    }

    let Some(active) = wave.as_ref() else {
        return;
    };
    let progress = (active.elapsed / active.long).min(1.0);
    let front = front(progress, active.reach);
    let rebound = pulse((active.elapsed - 0.095) / 0.15);
    let reach_squared = active.reach * active.reach;
    for (parent, mut patch) in &mut patches {
        let Ok(tile) = tiles.get(parent.parent()) else {
            continue;
        };
        let center = tile.translation.truncate() + patch.translation.truncate();
        let distance_squared = center.distance_squared(active.origin);
        let height = if distance_squared < reach_squared && progress < 1.0 {
            let distance = distance_squared.sqrt();
            let center_weight = (1.0 - distance / TILE_SIZE).max(0.0);
            let crest = pulse((front - distance) / WIDTH);
            let steps = crest * (LIFT_STEPS + 4.0 * center_weight) + 5.0 * rebound * center_weight;
            steps.round() * LIFT_STEP
        } else {
            0.0
        };
        if patch.translation.z != height {
            patch.translation.z = height;
        }
    }
    if progress >= 1.0 {
        *wave = None;
    }
}

/// How far out the wave is.
pub(crate) fn front(progress: f32, reach: f32) -> f32 {
    // Ease out while keeping enough speed for the trailing edge to clear the floor.
    let travel = progress + 0.45 * progress * (1.0 - progress);
    START_FRONT.lerp(reach + WIDTH, travel)
}

fn pulse(phase: f32) -> f32 {
    (std::f32::consts::PI * phase.clamp(0.0, 1.0)).sin().powi(2)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn flip_raises_floor_patches_in_order_and_leaves_them_flat() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_message::<GenerateFloorMessage>()
            .add_message::<Landing>()
            .add_systems(Update, update_ground_shockwave);

        let world = app.world_mut();
        let player = world
            .spawn((Player, Transform::from_xyz(100.0, 0.0, 0.0)))
            .id();
        let tile = world
            .spawn((TileMarker, Transform::from_xyz(100.0, 0.0, -2.0)))
            .id();
        let [near, far, outside] = [2.5, 12.5, 42.5].map(|x| {
            world
                .spawn((GroundPatch, ChildOf(tile), Transform::from_xyz(x, 0.0, 0.0)))
                .id()
        });
        world.spawn((ChildOf(player), CircularStrike(25.0)));

        let heights = |app: &App| {
            [near, far, outside]
                .map(|patch| app.world().get::<Transform>(patch).unwrap().translation.z)
        };
        app.update();
        assert_eq!(heights(&app), [3.0 * LIFT_STEP, 0.0, 0.0]);

        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(30));
        app.update();
        assert_eq!(heights(&app), [8.0 * LIFT_STEP, 0.0, 0.0]);

        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(60));
        app.update();
        assert_eq!(heights(&app), [0.0, 2.0 * LIFT_STEP, 0.0]);

        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(80));
        app.update();
        assert_eq!(heights(&app)[0], 4.0 * LIFT_STEP);

        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(330));
        app.update();
        assert_eq!(heights(&app), [0.0; 3]);
    }

    #[test]
    fn revenge_sends_out_one_wave_and_the_floor_ends_flat() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_message::<GenerateFloorMessage>()
            .add_message::<Landing>()
            .add_systems(Update, update_ground_shockwave);
        let world = app.world_mut();
        let player = world.spawn((Player, Transform::default(), Revenge::default())).id();
        let tile = world.spawn((TileMarker, Transform::default())).id();
        let patch = world
            .spawn((GroundPatch, ChildOf(tile), Transform::from_xyz(30., 0., 0.)))
            .id();
        let highest = |app: &mut App| {
            let mut top = 0_f32;
            for _ in 0..60 {
                app.world_mut().resource_mut::<Time>().advance_by(Duration::from_millis(16));
                app.update();
                top = top.max(app.world().get::<Transform>(patch).unwrap().translation.z);
            }
            assert_eq!(app.world().get::<Transform>(patch).unwrap().translation.z, 0.);
            top
        };
        assert_eq!(highest(&mut app), 0.);
        app.world_mut().get_mut::<Revenge>(player).unwrap().active = true;
        assert!(highest(&mut app) > 3. * LIFT_STEP);
        assert_eq!(highest(&mut app), 0.);
    }
}

use bevy::prelude::*;
use turborand::{rng::Rng, TurboRand};

use crate::{
    map::generation::{MapResource, TILE_SIZE},
    movement::easing::EaseTo,
    player::Player,
    stats::{Health, MovementSpeed},
};

use super::{eye::EYE_NOTICE_DISTANCE, pursue, EyeAttack, MawState, NOTICE_DISTANCE};

const ROAM_RADIUS: f32 = 18.0;
const WALK_SPEED_RATIO: f32 = 0.35;

#[derive(Component)]
pub(super) struct Wander {
    home: Vec2,
    destination: Option<Vec2>,
    pause: f32,
}

impl Wander {
    pub fn new(home: Vec2) -> Self {
        Self {
            home,
            destination: None,
            pause: 0.4,
        }
    }
}

pub(super) fn wander(
    players: Query<(&Transform, &Health), (With<Player>, Without<Wander>)>,
    mut roamers: Query<
        (
            &mut Transform,
            &mut Wander,
            &Health,
            &MovementSpeed,
            Option<&MawState>,
            Option<&EyeAttack>,
            Has<EaseTo>,
            Has<super::Knockup>,
        ),
        Without<Player>,
    >,
    time: Res<Time>,
    map: Res<MapResource>,
    rng: Local<Rng>,
) {
    let Ok((player, player_health)) = players.single() else {
        return;
    };
    if player_health.current == 0 {
        return;
    }

    let delta = time.delta_secs();
    for (mut transform, mut wander, health, speed, maw, eye, knocked_back, airborne) in &mut roamers
    {
        let from = transform.translation.xy();
        let notice = if eye.is_some() {
            EYE_NOTICE_DISTANCE
        } else {
            NOTICE_DISTANCE
        };
        if health.current == 0
            || knocked_back
            || airborne
            || maw.is_some_and(|state| !matches!(state, MawState::Pursuit))
            || eye.is_some_and(EyeAttack::is_aiming)
            || from.distance_squared(player.translation.xy()) <= notice.powi(2)
        {
            wander.destination = None;
            wander.pause = 0.4;
            continue;
        }

        if let Some(target) = wander.destination {
            let travel = speed.speed as f32 * WALK_SPEED_RATIO * delta;
            pursue(&mut transform, &map, target - from, travel, 0.0);
            let end = transform.translation.xy();
            if end.distance_squared(target) <= 0.01 || end == from {
                wander.destination = None;
                wander.pause = 0.35 + rng.f32() * 0.8;
            }
        } else {
            wander.pause -= delta;
            if wander.pause <= 0.0 {
                wander.destination = pick_destination(&map, &rng, from, wander.home);
                wander.pause = 0.35 + rng.f32() * 0.8;
            }
        }
    }
}

fn pick_destination(map: &MapResource, rng: &Rng, from: Vec2, home: Vec2) -> Option<Vec2> {
    if from.distance_squared(home) > ROAM_RADIUS.powi(2) && route_clear(map, from, home) {
        return Some(home);
    }

    (0..8)
        .map(|_| {
            let direction = Vec2::from_angle(rng.f32() * std::f32::consts::TAU);
            home + direction * (5.0 + rng.f32() * (ROAM_RADIUS - 5.0))
        })
        .find(|&to| from.distance_squared(to) >= 16.0 && route_clear(map, from, to))
}

fn route_clear(map: &MapResource, from: Vec2, to: Vec2) -> bool {
    if map.clip_player_move(from, to) != to {
        return false;
    }
    let samples = ((from.distance(to) / (TILE_SIZE / 4.0)).ceil() as u32).max(1);
    (1..=samples).all(|step| {
        let point = from.lerp(to, step as f32 / samples as f32);
        map.get_tile_at_world_pos(&point).is_some_and(|tile| tile.walkable)
    })
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::map::map::{Map, Room};

    #[test]
    fn idle_enemy_wanders_then_yields_when_player_enters_notice_range() {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(100));
        app.insert_resource(time)
            .insert_resource(MapResource::new(Map {
                rooms: vec![Room::new(IVec2::ZERO, 5)],
                bridges: vec![],
            }))
            .add_systems(Update, wander);

        let player = app
            .world_mut()
            .spawn((
                Player,
                Transform::from_xyz(80.0, 0.0, 0.0),
                Health::new(100),
            ))
            .id();
        let enemy = app
            .world_mut()
            .spawn((
                Transform::default(),
                Wander {
                    home: Vec2::ZERO,
                    destination: Some(Vec2::Y * 10.0),
                    pause: 0.0,
                },
                Health::new(100),
                MovementSpeed::new(20),
            ))
            .id();

        app.update();
        let position = app.world().get::<Transform>(enemy).unwrap().translation;
        assert!((position.y - 0.7).abs() < 0.001);

        app.world_mut()
            .get_mut::<Transform>(player)
            .unwrap()
            .translation = Vec3::X * 20.0;
        app.update();
        assert_eq!(
            app.world().get::<Transform>(enemy).unwrap().translation,
            position
        );
        assert!(app
            .world()
            .get::<Wander>(enemy)
            .unwrap()
            .destination
            .is_none());
    }

    #[test]
    fn wander_routes_avoid_pillars_and_platform_gaps() {
        let map = MapResource::new(Map {
            rooms: vec![Room::new(IVec2::ZERO, 4), Room::new(IVec2::new(10, 0), 3)],
            bridges: vec![],
        });
        assert!(route_clear(&map, Vec2::ZERO, Vec2::Y * 15.0));
        assert!(!route_clear(
            &map,
            Vec2::new(20.0, -25.0),
            Vec2::new(20.0, 5.0)
        ));
        assert!(!route_clear(&map, Vec2::ZERO, Vec2::X * 100.0));
    }
}

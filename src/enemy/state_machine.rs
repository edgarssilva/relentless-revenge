use bevy::prelude::*;

use crate::{
    map::generation::MapResource,
    movement::easing::EaseTo,
    player::{Player, PlayerHit},
    stats::{Cooldown, Damage, Health, MovementSpeed},
};

use super::{facing, pursue, ContactRecovery, CONTACT_DISTANCE, NOTICE_DISTANCE};

const WINDUP: f32 = 0.55;
const LUNGE_TRIGGER_DISTANCE: f32 = 13.0;
const LUNGE: f32 = 0.24;
const LUNGE_SPEED: f32 = 44.0;
const RECOVERY: f32 = 0.55;
const HIT_RADIUS: f32 = 8.0;

#[derive(Component, Default)]
pub(crate) enum MawState {
    #[default]
    Pursuit,
    Windup {
        remaining: f32,
        direction: Vec2,
    },
    Lunge {
        remaining: f32,
        direction: Vec2,
        hit: bool,
    },
    Recovery {
        remaining: f32,
    },
}

#[derive(Component)]
pub(super) struct MawPose(pub Entity);

pub(super) fn update_maw(
    mut players: Query<
        (&Transform, &mut Health, &mut ContactRecovery),
        (With<Player>, Without<MawState>),
    >,
    mut crawlers: Query<
        (
            &mut MawState,
            &mut Transform,
            &Health,
            &MovementSpeed,
            &Damage,
            &mut Cooldown,
            Has<EaseTo>,
            Has<super::Knockup>,
        ),
        Without<Player>,
    >,
    time: Res<Time>,
    map: Res<MapResource>,
    mut player_hits: MessageWriter<PlayerHit>,
) {
    let Ok((player, mut player_health, mut contact_recovery)) = players.single_mut() else {
        return;
    };
    let target = player.translation.xy();
    let dt = time.delta_secs();

    for (mut state, mut transform, health, speed, damage, mut cooldown, knocked_back, airborne) in
        &mut crawlers
    {
        if health.current == 0 || player_health.current == 0 {
            continue;
        }
        let knocked_back = knocked_back || airborne;
        let from = transform.translation.xy();
        match &mut *state {
            MawState::Pursuit => {
                if knocked_back {
                    continue;
                }
                let offset = target - from;
                let distance = offset.length();
                if distance <= LUNGE_TRIGGER_DISTANCE
                    && cooldown.is_ready()
                    && map.clip_player_move(from, target) == target
                {
                    let direction = offset
                        .try_normalize()
                        .unwrap_or((transform.rotation * -Vec3::Y).xy());
                    transform.rotation = facing(direction);
                    cooldown.reset();
                    *state = MawState::Windup {
                        remaining: WINDUP,
                        direction,
                    };
                } else if distance <= NOTICE_DISTANCE {
                    pursue(
                        &mut transform,
                        &map,
                        offset,
                        speed.speed as f32 * dt,
                        CONTACT_DISTANCE,
                    );
                }
            }
            MawState::Windup {
                remaining,
                direction,
            } => {
                *remaining -= dt;
                if knocked_back {
                    *state = MawState::Recovery {
                        remaining: RECOVERY,
                    };
                } else if *remaining <= 0.0 {
                    *state = MawState::Lunge {
                        remaining: LUNGE,
                        direction: *direction,
                        hit: false,
                    };
                }
            }
            MawState::Lunge {
                remaining,
                direction,
                hit,
            } => {
                if knocked_back {
                    *state = MawState::Recovery {
                        remaining: RECOVERY,
                    };
                    continue;
                }

                let travel = LUNGE_SPEED * dt.min(*remaining);
                let (to, blocked) = clip_lunge(&map, from, *direction, travel);
                transform.translation = to.extend(transform.translation.z);
                if !*hit {
                    let closest = closest_point_on_segment(from, to, target);
                    if closest.distance_squared(target) <= HIT_RADIUS * HIT_RADIUS
                        && map.clip_player_move(closest, target) == target
                        && map
                            .get_aprox_tile(&target)
                            .is_some_and(|tile| tile.walkable)
                    {
                        let lost = player_health.damage(damage);
                        if lost > 0 {
                            player_hits.write(PlayerHit(lost));
                            contact_recovery.start();
                        }
                        *hit = true;
                    }
                }

                *remaining -= dt;
                if blocked || *remaining <= 0.0 {
                    *state = MawState::Recovery {
                        remaining: RECOVERY,
                    };
                }
            }
            MawState::Recovery { remaining } => {
                *remaining -= dt;
                if *remaining <= 0.0 {
                    *state = MawState::Pursuit;
                }
            }
        }
    }
}

impl MawState {
    pub(crate) fn is_committed(&self) -> bool {
        matches!(self, Self::Windup { .. } | Self::Lunge { .. })
    }

    pub(crate) fn debug_sweep(&self, map: &MapResource, from: Vec2) -> Option<(Vec2, f32, bool)> {
        let (time, direction, active) = match *self {
            Self::Windup { direction, .. } => (LUNGE, direction, false),
            Self::Lunge {
                remaining,
                direction,
                hit: false,
            } => (remaining, direction, true),
            _ => return None,
        };
        let (end, _) = clip_lunge(map, from, direction, time * LUNGE_SPEED);
        Some((end, HIT_RADIUS, active))
    }
}

fn clip_lunge(map: &MapResource, from: Vec2, direction: Vec2, travel: f32) -> (Vec2, bool) {
    // Sample walkable tiles along the lunge and clip each step against pillars.
    let steps = ((travel / 2.0).ceil() as u32).max(1);
    let step = direction * (travel / steps as f32);
    let mut at = from;
    for _ in 0..steps {
        let intended = at + step;
        let next = map.clip_player_move(at, intended);
        if !map.get_aprox_tile(&next).is_some_and(|tile| tile.walkable) {
            return (at, true);
        }
        if next != intended {
            return (next, true);
        }
        at = next;
    }
    (at, false)
}

pub(crate) fn closest_point_on_segment(from: Vec2, to: Vec2, target: Vec2) -> Vec2 {
    let travel = to - from;
    let length_squared = travel.length_squared();
    if length_squared == 0.0 {
        return from;
    }
    from + travel * ((target - from).dot(travel) / length_squared).clamp(0.0, 1.0)
}

pub(super) fn update_maw_pose(
    states: Query<&MawState>,
    mut models: Query<(&MawPose, &mut Transform)>,
) {
    for (pose, mut transform) in &mut models {
        let Ok(state) = states.get(pose.0) else {
            continue;
        };
        let (height, forward) = match *state {
            MawState::Pursuit => (1.0, 0.0),
            MawState::Windup { remaining, .. } => {
                let progress = 1.0 - remaining / WINDUP;
                (1.0 - 0.38 * progress, -2.0 * progress)
            }
            MawState::Lunge { .. } => (0.8, 0.8),
            MawState::Recovery { remaining } => (1.0 - 0.2 * remaining / RECOVERY, 0.0),
        };
        transform.scale = Vec3::new(1.0, height, 1.0);
        transform.translation.z = forward;
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::map::map::{Map, Room};

    #[test]
    fn maw_commits_to_its_lunge_and_hits_at_most_once() {
        for sidestep in [0.0, 10.0] {
            let mut app = App::new();
            let mut time = Time::<()>::default();
            time.advance_by(Duration::from_millis(50));
            app.insert_resource(time)
                .insert_resource(MapResource::new(Map {
                    rooms: vec![Room::new(IVec2::ZERO, 4)],
                    bridges: vec![],
                }))
                .add_message::<PlayerHit>()
                .add_systems(
                    Update,
                    (update_maw, crate::enemy::apply_body_contact).chain(),
                );

            let player = app
                .world_mut()
                .spawn((
                    Player,
                    Health::new(100),
                    Transform::from_xyz(7.0, 0.0, 0.0),
                    ContactRecovery::default(),
                ))
                .id();
            let mut cooldown = Cooldown::new(1450);
            cooldown.update(Duration::from_secs(2));
            let crawler = app
                .world_mut()
                .spawn((
                    MawState::Pursuit,
                    Transform::default(),
                    Health::new(100),
                    MovementSpeed::new(20),
                    Damage::new(10),
                    crate::enemy::BodyContact::new(4.5, 3),
                    cooldown,
                ))
                .id();

            app.update();
            assert!(matches!(
                app.world().get::<MawState>(crawler),
                Some(MawState::Windup { direction, .. }) if *direction == Vec2::X
            ));
            app.world_mut()
                .get_mut::<Transform>(player)
                .unwrap()
                .translation
                .y = sidestep;
            for _ in 0..5 {
                app.update();
            }
            assert_eq!(app.world().get::<Health>(player).unwrap().current, 100);
            for _ in 0..12 {
                app.update();
            }

            assert!(matches!(
                app.world().get::<MawState>(crawler),
                Some(MawState::Recovery { .. })
            ));
            let position = app.world().get::<Transform>(crawler).unwrap().translation;
            assert!(position.x > 7.0);
            assert_eq!(position.y, 0.0);
            let expected_health = if sidestep == 0.0 { 90 } else { 100 };
            assert_eq!(
                app.world().get::<Health>(player).unwrap().current,
                expected_health
            );
        }
    }
}

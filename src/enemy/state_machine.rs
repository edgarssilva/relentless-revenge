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
fn hit_radius(body: &super::BodyContact) -> f32 {
    body.radius() + super::PLAYER_BODY_RADIUS
}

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
            &super::BodyContact,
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

    for (
        mut state,
        mut transform,
        health,
        speed,
        damage,
        body,
        mut cooldown,
        knocked_back,
        airborne,
    ) in &mut crawlers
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
                if distance <= LUNGE_TRIGGER_DISTANCE.max(hit_radius(body) + 5.0)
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
                    if closest.distance_squared(target) <= hit_radius(body).powi(2)
                        && map.clip_player_move(closest, target) == target
                        && map
                            .get_tile_at_world_pos(&target)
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
    pub(super) fn attack_pose(&self, previous: (f32, f32), dt: f32) -> (f32, f32) {
        match *self {
            Self::Pursuit => (0.0, 0.0),
            Self::Windup { remaining, .. } => (1.0 - remaining / WINDUP, 0.0),
            Self::Lunge { remaining, .. } => {
                let bite = ((LUNGE - remaining) / 0.08).clamp(0.0, 1.0);
                (1.0 - bite, bite)
            }
            Self::Recovery { remaining } => {
                // A stagger can interrupt the crouch before the jaws open.
                // Relax the last visible pose over the remaining recovery time.
                let fade = remaining / (remaining + dt).min(RECOVERY);
                (previous.0 * fade, previous.1 * fade)
            }
        }
    }

    pub(crate) fn is_committed(&self) -> bool {
        matches!(self, Self::Windup { .. } | Self::Lunge { .. })
    }

    pub(crate) fn debug_sweep(
        &self,
        map: &MapResource,
        from: Vec2,
        body: &super::BodyContact,
    ) -> Option<(Vec2, f32, bool)> {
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
        Some((end, hit_radius(body), active))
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
        if !map.get_tile_at_world_pos(&next).is_some_and(|tile| tile.walkable) {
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

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::map::map::{Map, Room};

    #[test]
    fn interrupted_windup_relaxes_without_biting() {
        let crouch = MawState::Windup {
            remaining: WINDUP / 2.0,
            direction: Vec2::X,
        }
        .attack_pose((0.0, 0.0), 0.05);
        assert_eq!(crouch, (0.5, 0.0));
        let recovery = MawState::Recovery {
            remaining: RECOVERY / 2.0,
        };
        assert_eq!(recovery.attack_pose(crouch, RECOVERY / 2.0), (0.25, 0.0));
        assert_eq!(recovery.attack_pose((0.0, 1.0), RECOVERY / 2.0), (0.0, 0.5));
    }

    #[test]
    fn maw_commits_to_its_lunge_and_hits_at_most_once() {
        for (sidestep, radius, expected_health) in
            [(0.0, 4.5, 90), (10.0, 4.5, 100), (10.0, 8.325, 90)]
        {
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
                    crate::enemy::BodyContact::new(radius, 3),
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

            assert_eq!(
                app.world().get::<Health>(player).unwrap().current,
                expected_health
            );
        }
    }
}

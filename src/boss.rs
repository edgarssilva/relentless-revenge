use bevy::{light::NotShadowCaster, mesh::primitives::AnnulusMeshBuilder, prelude::*};
use bevy_rapier2d::prelude::{
    ActiveCollisionTypes, ActiveEvents, Collider, CollisionGroups, RigidBody,
};

use crate::{
    attack::Damageable,
    collision::BodyLayers,
    enemy::{BodyContact, ContactRecovery, EyeBolt, HitFlash},
    layers::world_z,
    manifest::boss::BossData,
    map::generation::MapResource,
    player::{Player, PlayerHit},
    rendering::{actor_material, toon_material, ActorOutline, ToonMaterial, ToonRamp},
    stats::{Damage, Health, XP},
};

const SLAM_RADIUS: f32 = 15.0;
const SLAM_WINDUP: f32 = 0.85;
const SPREAD_WINDUP: f32 = 0.65;
const RECOVERY: f32 = 0.9;

#[derive(Component)]
pub(crate) struct Boss;

#[derive(Clone, Copy)]
enum Move {
    Slam { origin: Vec2, target: Vec2 },
    Spread { direction: Vec2 },
}

#[derive(Component)]
pub(crate) struct SlimeAttack {
    phase: Phase,
    next_slam: bool,
}

enum Phase {
    Ready,
    Windup { attack: Move, timer: Timer },
    Recover(Timer),
}

#[derive(Component)]
pub(crate) struct SlimeBody(Entity);

#[derive(Component)]
pub(crate) struct SlamWarning(Entity);

#[derive(Bundle)]
struct BossBundle {
    boss: Boss,
    name: Name,
    attack: SlimeAttack,
    health: Health,
    damage: Damage,
    xp: XP,
    damageable: Damageable,
    contact: BodyContact,
    transform: Transform,
    visibility: Visibility,
    collider: Collider,
    rigid_body: RigidBody,
    active_events: ActiveEvents,
    collision_types: ActiveCollisionTypes,
    collision_groups: CollisionGroups,
}

pub(crate) fn spawn_slime(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ToonMaterial>,
    data: &BossData,
    position: Vec2,
) -> Entity {
    let radius = data.hitbox.min_element() / 2.0;
    let boss = commands
        .spawn(BossBundle {
            boss: Boss,
            name: Name::new(data.name.clone()),
            attack: SlimeAttack {
                phase: Phase::Ready,
                next_slam: true,
            },
            health: Health::new(data.health),
            damage: Damage::new(data.damage),
            xp: XP::new(data.xp),
            damageable: Damageable,
            contact: BodyContact::new(radius, (data.damage / 5).max(1)),
            transform: Transform::from_translation(position.extend(world_z::MAP)),
            visibility: Visibility::default(),
            collider: Collider::ball(radius),
            rigid_body: RigidBody::KinematicPositionBased,
            active_events: ActiveEvents::COLLISION_EVENTS,
            collision_types: ActiveCollisionTypes::all(),
            collision_groups: CollisionGroups::new(BodyLayers::ENEMY, BodyLayers::PLAYER_ATTACK),
        })
        .id();

    let globe = meshes.add(Sphere::new(1.0).mesh().uv(24, 12));
    let body_material = materials.add(actor_material(ToonRamp::Violet, ActorOutline::Enemy));
    let eye_material = materials.add(actor_material(ToonRamp::CrimsonEdge, ActorOutline::Enemy));
    commands
        .spawn((
            ChildOf(boss),
            SlimeBody(boss),
            Transform::default(),
            Visibility::default(),
        ))
        .with_children(|body| {
            body.spawn((
                Mesh3d(globe.clone()),
                MeshMaterial3d(body_material),
                Transform::from_xyz(0.0, 0.0, 6.5).with_scale(Vec3::new(radius, radius, 8.5)),
            ));
            for x in [-4.6, 4.6] {
                body.spawn((
                    Mesh3d(globe.clone()),
                    MeshMaterial3d(eye_material.clone()),
                    Transform::from_xyz(x, -10.0, 8.0).with_scale(Vec3::new(2.0, 1.8, 2.4)),
                ));
            }
        });
    let warning_mesh = meshes.add(AnnulusMeshBuilder::new(SLAM_RADIUS - 1.5, SLAM_RADIUS, 48));
    let warning_material = materials.add(toon_material(ToonRamp::CrimsonEdge));
    commands.spawn((
        ChildOf(boss),
        SlamWarning(boss),
        Mesh3d(warning_mesh),
        MeshMaterial3d(warning_material),
        Transform::default(),
        Visibility::Hidden,
        NotShadowCaster,
    ));
    boss
}

pub(crate) fn update_slime(
    mut players: Query<
        (&Transform, &mut Health, &mut ContactRecovery),
        (With<Player>, Without<Boss>),
    >,
    mut bosses: Query<
        (&mut Transform, &Health, &Damage, &mut SlimeAttack),
        (With<Boss>, Without<Player>),
    >,
    map: Res<MapResource>,
    time: Res<Time>,
    mut hits: MessageWriter<PlayerHit>,
    mut commands: Commands,
) {
    let Ok((player, mut player_health, mut contact_recovery)) = players.single_mut() else {
        return;
    };
    for (mut transform, health, damage, mut slime) in &mut bosses {
        if health.current == 0 || player_health.current == 0 {
            continue;
        }
        let position = transform.translation.truncate();
        let player_position = player.translation.truncate();
        match &mut slime.phase {
            Phase::Ready => {
                if position.distance_squared(player_position) > 85.0_f32.powi(2) {
                    continue;
                }
                let direction = (player_position - position)
                    .try_normalize()
                    .unwrap_or(Vec2::NEG_Y);
                transform.rotation = Quat::from_rotation_z(direction.x.atan2(-direction.y));
                let (attack, duration) = if slime.next_slam {
                    let target = map.clip_player_move(position, player_position);
                    let target = if map
                        .get_aprox_tile(&target)
                        .is_some_and(|tile| tile.walkable)
                    {
                        target
                    } else {
                        position
                    };
                    (
                        Move::Slam {
                            origin: position,
                            target,
                        },
                        SLAM_WINDUP,
                    )
                } else {
                    (Move::Spread { direction }, SPREAD_WINDUP)
                };
                slime.phase = Phase::Windup {
                    attack,
                    timer: Timer::from_seconds(duration, TimerMode::Once),
                };
                slime.next_slam = !slime.next_slam;
            }
            Phase::Windup { attack, timer } => {
                timer.tick(time.delta());
                if let Move::Slam { origin, target } = *attack {
                    let travel = slime_jump_progress(timer);
                    transform.translation = origin.lerp(target, travel).extend(world_z::MAP);
                }
                if !timer.is_finished() {
                    continue;
                }
                match *attack {
                    Move::Slam { target, .. } => {
                        if player_position.distance_squared(target) <= SLAM_RADIUS.powi(2)
                            && map.clip_player_move(target, player_position) == player_position
                        {
                            let lost = player_health.damage(damage);
                            if lost > 0 {
                                hits.write(PlayerHit(lost));
                                contact_recovery.start();
                            }
                        }
                    }
                    Move::Spread { direction } => {
                        for angle in [-0.40, -0.20, 0.0, 0.20, 0.40] {
                            EyeBolt::spawn(
                                &mut commands,
                                position,
                                Vec2::from_angle(angle).rotate(direction),
                                32.0,
                                2.0,
                                Damage::new(damage.amount / 2),
                            );
                        }
                    }
                }
                slime.phase = Phase::Recover(Timer::from_seconds(RECOVERY, TimerMode::Once));
            }
            Phase::Recover(timer) => {
                if timer.tick(time.delta()).is_finished() {
                    slime.phase = Phase::Ready;
                }
            }
        }
    }
}

fn slime_jump_progress(timer: &Timer) -> f32 {
    ((timer.fraction() - 0.5) * 2.0).clamp(0.0, 1.0)
}

impl SlimeAttack {
    pub(crate) fn is_slamming(&self) -> bool {
        matches!(
            self.phase,
            Phase::Windup {
                attack: Move::Slam { .. },
                ..
            }
        )
    }
}

pub(crate) fn update_slime_visuals(
    bosses: Query<(&SlimeAttack, &Transform, Has<HitFlash>), With<Boss>>,
    mut bodies: Query<(&SlimeBody, &mut Transform), (Without<Boss>, Without<SlamWarning>)>,
    mut warnings: Query<
        (&SlamWarning, &mut Transform, &mut Visibility),
        (Without<Boss>, Without<SlimeBody>),
    >,
) {
    for (body, mut pose) in &mut bodies {
        let Ok((slime, _, flashed)) = bosses.get(body.0) else {
            continue;
        };
        let height = match &slime.phase {
            Phase::Windup {
                attack: Move::Slam { .. },
                timer,
            } => {
                1.0 - (timer.fraction() / 0.5).clamp(0.0, 1.0) * 0.45
                    + slime_jump_progress(timer) * 0.35
            }
            Phase::Windup {
                attack: Move::Spread { .. },
                timer,
            } => 1.0 + timer.fraction() * 0.45,
            Phase::Recover(timer) => 0.76 + timer.fraction() * 0.24,
            Phase::Ready => 1.0,
        };
        let width = if flashed { 1.10 } else { 1.0 };
        pose.scale = Vec3::new(width, width, height);
        pose.translation.z = if let Phase::Windup {
            attack: Move::Slam { .. },
            timer,
        } = &slime.phase
        {
            (slime_jump_progress(timer) * std::f32::consts::PI).sin() * 12.0
        } else {
            0.0
        };
    }
    for (warning, mut pose, mut visible) in &mut warnings {
        let Ok((slime, boss, _)) = bosses.get(warning.0) else {
            continue;
        };
        if let Phase::Windup {
            attack: Move::Slam { target, .. },
            ..
        } = &slime.phase
        {
            pose.translation =
                boss.rotation.inverse() * (target.extend(world_z::MAP + 0.65) - boss.translation);
            *visible = Visibility::Inherited;
        } else {
            *visible = Visibility::Hidden;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::map::map::{Map, Room};

    #[test]
    fn boss_slam_commits_to_its_target_then_fires_a_spread() {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(100));
        app.insert_resource(time)
            .insert_resource(MapResource::new(Map {
                rooms: vec![Room::new(IVec2::ZERO, 5)],
                bridges: vec![],
            }))
            .add_message::<PlayerHit>()
            .add_systems(Update, update_slime);
        let player = app
            .world_mut()
            .spawn((
                Player,
                Health::new(100),
                ContactRecovery::default(),
                Transform::from_xyz(0.0, -22.0, 0.0),
            ))
            .id();
        let boss = app
            .world_mut()
            .spawn((
                Boss,
                Health::new(360),
                Transform::default(),
                Damage::new(50),
                SlimeAttack {
                    phase: Phase::Ready,
                    next_slam: true,
                },
            ))
            .id();

        app.update();
        assert!(matches!(
            app.world().get::<SlimeAttack>(boss).unwrap().phase,
            Phase::Windup { attack: Move::Slam { target, .. }, .. } if target == Vec2::new(0.0, -22.0)
        ));
        app.world_mut()
            .get_mut::<Transform>(player)
            .unwrap()
            .translation
            .y = -4.0;
        for _ in 0..9 {
            app.update();
        }
        assert_eq!(
            app.world().get::<Transform>(boss).unwrap().translation.y,
            -22.0
        );
        assert_eq!(app.world().get::<Health>(player).unwrap().current, 100);

        for _ in 0..19 {
            app.update();
        }
        let mut bolts = app.world_mut().query::<&EyeBolt>();
        assert_eq!(bolts.iter(app.world()).count(), 5);
    }
}

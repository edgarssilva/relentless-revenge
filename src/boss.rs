use bevy::{
    gltf::GltfAssetLabel,
    light::NotShadowCaster,
    mesh::{
        morph::{MeshMorphWeights, MorphWeights},
        primitives::AnnulusMeshBuilder,
    },
    prelude::*,
};
use bevy_rapier2d::prelude::{
    ActiveCollisionTypes, ActiveEvents, Collider, CollisionGroups, RigidBody,
};

use crate::{
    animation::PoseStyle,
    attack::{ChargePhase, Damageable},
    collision::BodyLayers,
    enemy::{BodyContact, ContactRecovery, EnemyPrimitive, EyeBolt, HitFlash},
    layers::world_z,
    manifest::{boss::BossData, floor::DomainData},
    map::generation::MapResource,
    movement::easing::{clip_player_ease, EaseTo},
    player::combat::RunUpgrade,
    player::{Player, PlayerHit},
    rendering::{actor_material, toon_material, ActorOutline, ToonMaterial, ToonRamp},
    stats::{Damage, Health, XP},
};

pub(crate) const NOTICE_DISTANCE: f32 = 85.0;
const SLAM_RADIUS: f32 = 15.0;
const SLAM_WINDUP: f32 = 0.85;
const SPREAD_WINDUP: f32 = 0.65;
const RECOVERY: f32 = 0.9;

#[derive(Component)]
pub(crate) struct Boss;

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum BossKind {
    #[default]
    DemonSlime,
    BellKeeper,
}

impl BossKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::DemonSlime => "Demon Slime",
            Self::BellKeeper => "Bell Keeper",
        }
    }

    pub fn power(self) -> RunUpgrade {
        match self {
            Self::DemonSlime => RunUpgrade::DamagingDash,
            Self::BellKeeper => RunUpgrade::ChainHook,
        }
    }
}

#[derive(Component)]
pub(crate) struct HookReady;

fn pull(map: &MapResource, target: &mut Transform, anchor: Vec2) {
    let from = target.translation.xy();
    let offset = from - anchor;
    if offset.length() > 13.0 {
        let end = anchor + offset.normalize() * 13.0;
        target.translation = clip_player_ease(map, from, end, false).extend(target.translation.z);
    }
}

// Spend the hook on the first swing after a dash, including a miss.
pub(crate) fn chain_hook(
    mut players: Query<
        (Entity, &mut Transform, &ChargePhase),
        (With<Player>, With<HookReady>, Added<ChargePhase>),
    >,
    mut targets: Query<(&mut Transform, &Health, Has<Boss>), (With<Damageable>, Without<Player>)>,
    map: Res<MapResource>,
    mut commands: Commands,
) {
    let Ok((entity, mut player, charge)) = players.single_mut() else {
        return;
    };
    commands.entity(entity).remove::<HookReady>();
    let origin = player.translation.xy();
    let nearest = targets
        .iter_mut()
        .filter(|(pose, hp, _)| {
            let delta = pose.translation.xy() - origin;
            hp.current > 0
                && delta.length() > 13.0
                && delta.length() <= 75.0
                && delta.normalize().dot(charge.forward) >= 0.9
                && map.clip_player_move(origin, pose.translation.xy()) == pose.translation.xy()
        })
        .min_by_key(|(pose, _, _)| (pose.translation.xy().distance_squared(origin) * 100.0) as u32);
    if let Some((mut target, _, boss)) = nearest {
        if boss {
            pull(&map, &mut player, target.translation.xy());
        } else {
            pull(&map, &mut target, origin);
        }
    }
}

#[derive(Clone, Copy)]
enum Move {
    Slam { origin: Vec2, target: Vec2 },
    Spread { direction: Vec2 },
    Hook { target: Vec2 },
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
    assets: &AssetServer,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ToonMaterial>,
    data: &BossData,
    domain: &DomainData,
    kind: BossKind,
    position: Vec2,
) -> Entity {
    let radius = data.hitbox.min_element() / 2.0;
    let health = (data.health as f32 * domain.boss_health).round() as u32;
    let damage = (data.damage as f32 * domain.boss_damage).round() as u32;
    let boss = commands
        .spawn(BossBundle {
            boss: Boss,
            name: Name::new(kind.name()),
            attack: SlimeAttack {
                phase: Phase::Ready,
                next_slam: true,
            },
            health: Health::new(health),
            damage: Damage::new(damage),
            xp: XP::new(data.xp),
            damageable: Damageable,
            contact: BodyContact::new(radius, (damage / 5).max(1)),
            transform: Transform::from_translation(position.extend(world_z::MAP)),
            visibility: Visibility::default(),
            collider: Collider::ball(radius),
            rigid_body: RigidBody::KinematicPositionBased,
            active_events: ActiveEvents::COLLISION_EVENTS,
            collision_types: ActiveCollisionTypes::all(),
            collision_groups: CollisionGroups::new(BodyLayers::ENEMY, BodyLayers::PLAYER_ATTACK),
        })
        .id();

    commands.entity(boss).insert(kind);
    let body = commands
        .spawn((
            ChildOf(boss),
            SlimeBody(boss),
            Transform::from_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            MorphWeights::new(vec![0.0; 3], None).unwrap(),
            Visibility::default(),
        ))
        .id();
    use ToonRamp::{Charcoal, Crimson, Ivory, Rust, Violet};
    let skin = if kind == BossKind::BellKeeper {
        ToonRamp::Ice
    } else {
        Violet
    };
    for (primitive, ramp) in [skin, Charcoal, Crimson, Ivory, Rust]
        .into_iter()
        .enumerate()
    {
        let label = GltfAssetLabel::Primitive { mesh: 0, primitive };
        commands.spawn((
            ChildOf(body),
            EnemyPrimitive(boss),
            Mesh3d(assets.load(label.from_asset("models/enemies/demon_slime.glb"))),
            MeshMorphWeights::Reference(body),
            MeshMaterial3d(materials.add(actor_material(ramp, ActorOutline::Enemy))),
        ));
    }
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
        (
            &mut Transform,
            &mut Health,
            &mut ContactRecovery,
            Has<EaseTo>,
        ),
        (With<Player>, Without<Boss>),
    >,
    mut bosses: Query<
        (
            &mut Transform,
            &Health,
            &Damage,
            &mut SlimeAttack,
            Option<&BossKind>,
        ),
        (With<Boss>, Without<Player>),
    >,
    map: Res<MapResource>,
    time: Res<Time>,
    mut hits: MessageWriter<PlayerHit>,
    mut commands: Commands,
) {
    let Ok((mut player, mut player_health, mut contact_recovery, moving)) = players.single_mut()
    else {
        return;
    };
    for (mut transform, health, damage, mut slime, kind) in &mut bosses {
        if health.current == 0 || player_health.current == 0 {
            continue;
        }
        let position = transform.translation.truncate();
        let player_position = player.translation.truncate();
        match &mut slime.phase {
            Phase::Ready => {
                if position.distance_squared(player_position) > NOTICE_DISTANCE.powi(2) {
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
                    if kind == Some(&BossKind::BellKeeper) {
                        (
                            Move::Hook {
                                target: player_position,
                            },
                            SLAM_WINDUP,
                        )
                    } else {
                        (Move::Spread { direction }, SPREAD_WINDUP)
                    }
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
                    Move::Hook { target } => {
                        if !moving
                            && player_position.distance(target) <= SLAM_RADIUS
                            && map.clip_player_move(position, player_position) == player_position
                        {
                            pull(&map, &mut player, position);
                            let lost = player_health.damage(&Damage::new(damage.amount / 2));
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
                                Damage::new(damage.amount * 3 / 4),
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
    // Blender's Compress, Leap and Inhale keys keep the bell rigid.
    fn pose(&self, style: PoseStyle) -> ([f32; 3], f32) {
        match &self.phase {
            Phase::Windup {
                attack: Move::Slam { .. },
                timer,
            } => {
                let jump = slime_jump_progress(timer);
                let lift = (jump * std::f32::consts::PI).sin().max(0.0);
                let t = style.fraction(timer);
                let crouch = (t * 2.0).min(1.0);
                let stretch = ((t * 2.0 - 1.0).max(0.0) * std::f32::consts::PI).sin().max(0.0);
                ([crouch * (1.0 - stretch), stretch, 0.0], lift * 12.0)
            }
            Phase::Windup {
                attack: Move::Spread { .. } | Move::Hook { .. },
                timer,
            } => ([0.0, 0.0, style.fraction(timer)], 0.0),
            Phase::Recover(timer) => {
                let recoil = (1.0 - style.fraction(timer) * 2.0).max(0.0);
                (
                    [if self.next_slam { 0.4 } else { 1.0 } * recoil, 0.0, 0.0],
                    0.0,
                )
            }
            Phase::Ready => ([0.0; 3], 0.0),
        }
    }

    pub(crate) fn is_winding_up(&self) -> bool {
        matches!(self.phase, Phase::Windup { .. })
    }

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
    style: Res<PoseStyle>,
    bosses: Query<(&SlimeAttack, &Transform, Has<HitFlash>), With<Boss>>,
    mut bodies: Query<
        (&SlimeBody, &mut Transform, &mut MorphWeights),
        (Without<Boss>, Without<SlamWarning>),
    >,
    mut warnings: Query<
        (&SlamWarning, &mut Transform, &mut Visibility),
        (Without<Boss>, Without<SlimeBody>),
    >,
) {
    for (body, mut pose, mut morphs) in &mut bodies {
        let Ok((slime, _, flashed)) = bosses.get(body.0) else {
            continue;
        };
        let (weights, lift) = slime.pose(*style);
        morphs.weights_mut().copy_from_slice(&weights);
        pose.scale = Vec3::splat(if flashed { 1.10 } else { 1.0 });
        pose.translation.z = lift;
    }
    for (warning, mut pose, mut visible) in &mut warnings {
        let Ok((slime, boss, _)) = bosses.get(warning.0) else {
            continue;
        };
        if let Phase::Windup {
            attack: Move::Slam { target, .. } | Move::Hook { target },
            ..
        } = &slime.phase
        {
            pose.translation =
                boss.rotation.inverse() * (target.extend(world_z::GROUND_MARK) - boss.translation);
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
    fn hook_pulls_only_the_nearest_target_in_front_and_is_consumed() {
        let mut app = App::new();
        app.insert_resource(MapResource::new(Map {
            rooms: vec![Room::new(IVec2::ZERO, 5)],
            bridges: vec![],
        }))
        .add_systems(Update, chain_hook);
        let player = app
            .world_mut()
            .spawn((
                Player,
                Transform::default(),
                HookReady,
                ChargePhase {
                    forward: Vec2::NEG_Y,
                    timer: Timer::from_seconds(0.1, TimerMode::Once),
                    step: crate::player::combat::ComboStep::OPENING,
                },
            ))
            .id();
        let targets = [-35., 20., -25.].map(|y| {
            app.world_mut()
                .spawn((Damageable, Health::new(10), Transform::from_xyz(0., y, 0.)))
                .id()
        });
        app.update();
        assert!(app.world().get::<HookReady>(player).is_none());
        assert_eq!(
            targets.map(|id| app.world().get::<Transform>(id).unwrap().translation.y),
            [-35., 20., -13.]
        );
    }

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

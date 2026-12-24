use bevy::ecs::observer::On;
use bevy::image::Image;
use bevy::image::TextureAtlas;
use bevy::image::TextureAtlasLayout;
use bevy::prelude::Bundle;
use bevy::prelude::Event;
use bevy::reflect::Reflect;
use bevy::sprite::Sprite;
use bevy::time::TimerMode;
use bevy::{
    prelude::{
        default, Commands, Component, Entity, Handle, Quat, Query, Res, Transform, Vec2, Vec3,
    },
    time::{Time, Timer},
};
use bevy_rapier2d::prelude::{CollidingEntities, CollisionGroups};
use bevy_rapier2d::prelude::{ActiveCollisionTypes, ActiveEvents, Collider, Sensor};

use turborand::{rng::Rng, TurboRand};

use crate::layers::{local_z, world_z};
use crate::manifest::AttackData;
use crate::player::combat::{ComboStep, PlayerCombat, RunUpgrade, StrikePattern};
use crate::{
    collision::BodyLayers,
    movement::direction::Direction,
    movement::{
        easing::{EaseFunction, EaseTo},
        movement::Velocity,
    },
    state::State,
    stats::{Cooldown, CriticalHit, Damage, Revenge},
};

#[derive(Component)]
pub struct Attack;

#[derive(Component)]
pub(crate) struct CircularStrike(pub f32);

/// A stationary player attack. Keep ownership separate from transform parenting.
#[derive(Component)]
pub(crate) struct RelicBurst(pub Entity);

impl RelicBurst {
    pub fn spawn(commands: &mut Commands, owner: Entity, center: Vec2, radius: f32, damage: Damage) {
        commands.spawn((
            Self(owner),
            CircularStrike(radius),
            AttackBundle::new(Collider::ball(radius), 0.18, damage, true),
            Transform::from_translation(center.extend(world_z::PLAYER + local_z::PLAYER_MELEE_ATTACK)),
            bevy::prelude::Visibility::default(),
        ));
    }
}

#[derive(Component)]
pub struct Lifetime(pub Timer);

#[derive(Component)]
pub struct Breakable(pub u32);

#[derive(Component)]
pub struct Damageable;

#[derive(Component)]
pub struct CriticalStrike;

#[derive(Component)]
pub struct Knockback {
    pub force: f32,
    pub direction: Option<Vec2>,
}

#[derive(Component)]
#[component(storage = "SparseSet")]
pub(crate) struct ChargePhase {
    pub timer: Timer,
    pub step: ComboStep,
    pub forward: Vec2,
}

#[derive(Component)]
#[component(storage = "SparseSet")]
pub struct AttackPhase {
    pub timer: Timer,
    pub recovery: f32,
}

#[derive(Component)]
#[component(storage = "SparseSet")]
pub struct RecoverPhase {
    pub timer: Timer,
}

#[derive(Component)]
pub struct EntitiesHit(pub Vec<Entity>);

/**
 * Generic attack bundle, missing an transform that can be added alone or with an sprite
 */
#[derive(Bundle)]
struct AttackBundle {
    attack: Attack,
    entities_hit: EntitiesHit,
    collider: Collider,
    sensor: Sensor,
    events: ActiveEvents,
    collision_types: ActiveCollisionTypes,
    collision_groups: CollisionGroups,
    lifetime: Lifetime,
    damage: Damage,
}

impl AttackBundle {
    pub fn new(collider: Collider, duration: f32, damage: Damage, is_player_attack: bool) -> Self {
        let collision_groups = if is_player_attack {
            CollisionGroups::new(BodyLayers::PLAYER_ATTACK, BodyLayers::ENEMY)
        } else {
            CollisionGroups::new(BodyLayers::ENEMY_ATTACK, BodyLayers::PLAYER)
        };

        Self {
            attack: Attack,
            entities_hit: EntitiesHit(Vec::new()),
            collider,
            sensor: Sensor,
            events: ActiveEvents::COLLISION_EVENTS,
            collision_types: ActiveCollisionTypes::default()
                | ActiveCollisionTypes::KINEMATIC_STATIC,
            collision_groups,
            lifetime: Lifetime(Timer::from_seconds(duration, bevy::time::TimerMode::Once)),
            damage,
        }
    }
}

#[derive(Bundle)]
pub struct MeleeAttackBundle {
    attack: AttackBundle,
    transform: Transform,
    knockback: Knockback,
}

impl MeleeAttackBundle {
    pub fn new(
        position: Vec3,
        collider: Collider,
        duration: f32,
        damage: Damage,
        knockback: Knockback,
        is_player_attack: bool,
    ) -> Self {
        Self {
            attack: AttackBundle::new(collider, duration, damage, is_player_attack),
            transform: Transform::from_translation(position),
            knockback,
        }
    }
}

#[derive(Bundle)]
pub struct ProjectileBundle {
    attack: AttackBundle,
    sprite: Sprite,
    transform: Transform,
    velocity: Velocity,
    breakable: Breakable,
}

impl ProjectileBundle {
    pub fn new(
        texture: Handle<Image>,
        atlas: Handle<TextureAtlasLayout>,
        position: Vec3,
        rotation: f32,
        size: Vec2,
        duration: f32,
        damage: Damage,
        is_player_attack: bool,
        velocity: Velocity,
    ) -> Self {
        Self {
            attack: AttackBundle::new(
                Collider::cuboid(size.x / 2., size.y / 2.),
                duration,
                damage,
                is_player_attack,
            ),
            sprite: Sprite::from_atlas_image(
                texture.clone(),
                TextureAtlas {
                    layout: atlas,
                    index: 0,
                },
            ),
            transform: Transform {
                translation: position,
                rotation: Quat::from_rotation_z(rotation),
                // scale: Vec3::new(size.x, size.y, 1.0),
                ..default()
            },
            velocity,
            breakable: Breakable(1),
        }
    }
}

#[derive(Event)]
pub struct SpawnEnemyAttack {
    pub data: AttackData,
    pub position: Vec3,
    pub direction: Vec2,
    pub damage: Damage,
    pub enemy_size: Vec2,
}

pub fn attack_spawner_observer(spawn_attack: On<SpawnEnemyAttack>, mut commands: Commands) {
    match &spawn_attack.data {
        AttackData::Melee {
            size,
            duration,
            knockback,
        } => {
            let direction = Direction::from_vec2(spawn_attack.direction * -1.)
                .expect("Bad knockback direction");

            let offset = spawn_attack.direction * spawn_attack.enemy_size / 2.;

            commands.spawn(MeleeAttackBundle::new(
                spawn_attack.position + offset.extend(0.),
                Collider::cuboid(size.x / 4.0, size.y / 4.0),
                *duration,
                spawn_attack.damage,
                Knockback {
                    force: *knockback,
                    direction: Some(direction.vec()),
                },
                false,
            ));
        }
        AttackData::Ranged {
            texture,
            velocity,
            size,
            duration,
            atlas,
        } => {
            commands.spawn(ProjectileBundle::new(
                texture.clone(),
                atlas.clone(),
                spawn_attack.position,
                f32::atan2(spawn_attack.direction.y, spawn_attack.direction.x),
                *size / 2.,
                *duration,
                spawn_attack.damage,
                false,
                Velocity(spawn_attack.direction * *velocity, false),
            ));
        }
    }
}

#[derive(Component)]
#[require(CollidingEntities)]
pub(crate) struct DaggerSwing {
    pub size: Vec2,
    pub combo: u32,
    pub revenge: bool,
}

impl DaggerSwing {
    /// Right arm red, left arm blue, then both.
    pub fn blade(&self) -> crate::stats::Blade {
        use crate::stats::Blade::*;
        [Red, Blue, Both][self.combo.min(2) as usize]
    }

    pub const HEIGHT: f32 = 12.5;
    pub const LOCAL_Z: f32 = world_z::MAP + Self::HEIGHT - world_z::PLAYER;
    // The low edge of the cut must catch even a grounded Maw Crawler.
    pub const HALF_HEIGHT: f32 = 5.0;
}

pub(crate) fn dagger_outline(size: Vec2) -> [Vec2; 8] {
    let reach = size.x / 2.0;
    let width = size.y / 2.0;
    // The local origin is halfway to the tip. Start at the player,
    // widen around the blades, then round off the front corners.
    [
        Vec2::new(-reach, -width * 0.45),
        Vec2::new(0.0, -width),
        Vec2::new(reach * 0.7, -width * 0.85),
        Vec2::new(reach, -width * 0.45),
        Vec2::new(reach, width * 0.45),
        Vec2::new(reach * 0.7, width * 0.85),
        Vec2::new(0.0, width),
        Vec2::new(-reach, width * 0.45),
    ]
}

fn dagger_sweep(size: Vec2) -> Collider {
    Collider::convex_hull(&dagger_outline(size))
        .expect("Positive dagger reach and width define a convex sweep")
}

pub fn charge_phase_system(
    mut query: Query<(
        &mut ChargePhase,
        Option<&PlayerCombat>,
        &Damage,
        Option<&CriticalHit>,
        Option<&Revenge>,
        Option<&State>,
        &Transform,
        Entity,
    )>,
    rng: bevy::prelude::Local<Rng>,
    time: Res<Time>,
    mut commands: Commands,
) {
    for (mut charge_phase, build, damage, crit, revenge, state, transform, entity) in &mut query {
        charge_phase.timer.tick(time.delta());
        if charge_phase.timer.is_finished() {
            let forward = charge_phase.forward;
            let step = charge_phase.step;
            let (collider, offset, radius) = match step.pattern {
                StrikePattern::Forward { size } => {
                    (dagger_sweep(size), forward * (size.x / 2.0), None)
                }
                StrikePattern::Flip { radius } => {
                    (Collider::ball(radius), Vec2::ZERO, Some(radius))
                }
            };
            let swing = offset.extend(match step.pattern {
                StrikePattern::Forward { .. } => DaggerSwing::LOCAL_Z,
                StrikePattern::Flip { .. } => local_z::PLAYER_MELEE_ATTACK,
            });
            let inverse = transform.rotation.inverse();
            let rage_multiplier = revenge.map_or(1.0, Revenge::multiplier);
            let critical_hit = crit.filter(|crit| rng.chance(crit.chance));
            let crit_multiplier = critical_hit.map_or(1.0, |crit| crit.multiplier);
            let damage = Damage::new(
                (damage.amount as f32 * step.damage_scale * rage_multiplier * crit_multiplier)
                    .round() as u32,
            );
            if matches!(state, Some(State::Attacking(2)))
                && build.is_some_and(|b| b.has(RunUpgrade::EchoingSteel))
            {
                if let StrikePattern::Forward { size } = step.pattern {
                    commands.spawn((
                        Phantom(entity),
                        PendingCut {
                            delay: Timer::from_seconds(0.32, TimerMode::Once),
                            size,
                            damage: Damage::new(damage.amount.div_ceil(2)),
                        },
                        Transform::from_translation(transform.translation + swing)
                            .with_rotation(Quat::from_rotation_z(forward.to_angle())),
                    ));
                }
            }
            let mut attack = MeleeAttackBundle::new(
                inverse * swing,
                collider,
                step.active,
                damage,
                Knockback {
                    force: 7.,
                    direction: radius.is_none().then_some(forward),
                },
                true,
            );
            attack.transform.rotation = inverse * Quat::from_rotation_z(forward.to_angle());

            commands
                .entity(entity)
                .remove::<ChargePhase>()
                .insert(AttackPhase {
                    timer: Timer::from_seconds(step.active, TimerMode::Once),
                    recovery: step.recovery,
                })
                .with_children(|children| {
                    let mut swing = children.spawn(attack);
                    if let StrikePattern::Forward { size } = step.pattern {
                        swing.insert(DaggerSwing {
                            size,
                            combo: match state {
                                Some(State::Attacking(index)) => *index,
                                _ => 0,
                            },
                            revenge: revenge.is_some_and(|r| r.active),
                        });
                    }
                    if critical_hit.is_some() {
                        swing.insert(CriticalStrike);
                    }
                    if let Some(radius) = radius {
                        swing
                            .insert((CircularStrike(radius), bevy::prelude::Visibility::default()));
                    }
                });
            if step.lunge > 0.0 {
                commands.entity(entity).insert(EaseTo::new(
                    transform.translation.truncate() + forward * step.lunge,
                    EaseFunction::EaseOutQuad,
                    step.active,
                ));
            }
        }
    }
}

pub fn attack_phase_system(
    mut query: Query<(&mut AttackPhase, Entity)>,
    time: Res<Time>,
    mut commands: Commands,
) {
    for (mut attack_phase, entity) in query.iter_mut() {
        attack_phase.timer.tick(time.delta());
        if attack_phase.timer.is_finished() {
            commands
                .entity(entity)
                .remove::<AttackPhase>()
                .insert(RecoverPhase {
                    timer: Timer::from_seconds(attack_phase.recovery, TimerMode::Once),
                });
        }
    }
}

pub fn recover_phase_system(
    mut query: Query<(&mut RecoverPhase, &mut State, Entity)>,
    time: Res<Time>,
    mut commands: Commands,
) {
    for (mut recover_phase, mut state, entity) in query.iter_mut() {
        if recover_phase.timer.tick(time.delta()).is_finished() {
            state.set(State::Idle);
            commands.entity(entity).remove::<RecoverPhase>();
        }
    }
}

pub fn lifetimes(
    mut commands: Commands,
    mut lifetimes: Query<(Entity, &mut Lifetime)>,
    time: Res<Time>,
) {
    for (entity, mut lifetime) in lifetimes.iter_mut() {
        lifetime.0.tick(time.delta());

        if lifetime.0.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

//TODO: Check the collisions in its own system
pub fn projectile_break(mut commands: Commands, query: Query<(Entity, &Breakable)>) {
    for (entity, breakable) in query.iter() {
        if breakable.0 == 0 {
            commands.entity(entity).despawn();
        }
    }
}

pub fn tick_cooldown(mut query: Query<(&mut Cooldown, Option<&PlayerCombat>)>, time: Res<Time>) {
    for (mut cooldown, build) in &mut query {
        cooldown.recharge_dash(time.delta(), build.is_some_and(|b| b.has(RunUpgrade::LooseSpring)));
    }
}

#[derive(Component)]
pub(crate) struct Phantom(pub Entity);

#[derive(Component)]
pub(crate) struct PendingCut {
    delay: Timer,
    size: Vec2,
    damage: Damage,
}

pub(crate) fn echo_cuts(
    mut cuts: Query<(Entity, &mut PendingCut, &Phantom)>,
    owners: Query<&PlayerCombat>,
    time: Res<Time>,
    mut commands: Commands,
) {
    for (id, mut cut, owner) in &mut cuts {
        if !owners.contains(owner.0) {
            commands.entity(id).try_despawn();
        } else if cut.delay.tick(time.delta()).is_finished() {
            commands.entity(id).remove::<PendingCut>().insert((
                AttackBundle::new(dagger_sweep(cut.size), 0.20, cut.damage, true),
                DaggerSwing { size: cut.size, combo: 2, revenge: false },
                bevy::prelude::Visibility::default(),
            ));
        }
    }
}

pub(crate) fn heavy_landing(
    players: Query<(&Transform, &ChargePhase, &PlayerCombat), bevy::prelude::Added<ChargePhase>>,
    enemies: Query<(Entity, &Transform), (bevy::prelude::With<crate::enemy::Enemy>, bevy::prelude::Without<crate::boss::Boss>)>,
    map: Res<crate::map::generation::MapResource>,
    mut commands: Commands,
) {
    for (pose, charge, build) in &players {
        let StrikePattern::Flip { radius } = charge.step.pattern else { continue };
        if !build.has(RunUpgrade::HeavyLanding) {
            continue;
        }
        let center = pose.translation.truncate();
        for (target, body) in &enemies {
            let from = body.translation.truncate();
            let delta = from - center;
            if (13.0..=radius * 2.0).contains(&delta.length()) {
                let goal = center + delta.normalize() * 13.0;
                let end = crate::movement::easing::clip_player_ease(&map, from, goal, false);
                commands.entity(target).try_insert(EaseTo::new(end, EaseFunction::EaseInQuad, charge.step.windup * 0.85));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{f32::consts::FRAC_PI_2, time::Duration};

    use bevy::{
        prelude::{App, IntoScheduleConfigs, Update, With},
        time::{TimePlugin, TimeUpdateStrategy},
        transform::TransformPlugin,
    };
    use bevy_rapier2d::prelude::{NoUserData, RapierPhysicsPlugin, RigidBody};

    use super::*;
    use crate::{
        collision::damageable_collision,
        game_states::loading::GameAssets,
        player::{Player, PlayerHit},
        stats::Health,
    };

    #[test]
    fn dagger_sweep_covers_point_blank_and_flanks_without_reaching_behind() {
        let StrikePattern::Forward { size, .. } = ComboStep::OPENING.pattern else {
            panic!("Opening attack should sweep forward");
        };
        let collider = dagger_sweep(size);
        let center = Vec2::new(size.x / 2.0, 0.0);
        for point in [Vec2::ZERO, Vec2::new(12.0, 12.0), Vec2::new(12.0, -12.0)] {
            assert!(collider.contains_point(center, 0.0, point));
        }
        assert!(!collider.contains_point(center, 0.0, Vec2::new(-1.0, 0.0)));
    }

    fn combat_app() -> App {
        let mut app = App::new();
        app.add_plugins((
            TransformPlugin,
            TimePlugin,
            RapierPhysicsPlugin::<NoUserData>::pixels_per_meter(100.0),
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            60,
        )))
        .add_message::<PlayerHit>()
        .insert_resource(GameAssets {
            font: default(),
            map_texture: default(),
            shadow_texture: default(),
        })
        .add_systems(
            Update,
            (
                damageable_collision,
                charge_phase_system,
                attack_phase_system,
                recover_phase_system,
                lifetimes,
            )
                .chain(),
        );
        app.update();
        app
    }

    #[test]
    fn echo_repeats_once_at_the_original_position() {
        let mut app = combat_app();
        app.add_systems(Update, echo_cuts.after(charge_phase_system));
        let mut build = PlayerCombat::default();
        build.grant(RunUpgrade::EchoingSteel);
        let player = app.world_mut().spawn((
            Player, State::Attacking(2), Damage::new(10),
            Transform::from_xyz(0., 0., world_z::PLAYER),
            ChargePhase {
                timer: Timer::from_seconds(0.01, TimerMode::Once),
                step: build.steps()[2], forward: Vec2::X,
            }, build,
        )).id();
        let target = app.world_mut().spawn((
            crate::enemy::Enemy, Damageable, Health::new(30),
            Transform::from_xyz(12., 0., 0.),
            RigidBody::KinematicPositionBased, Collider::ball(2.0),
            CollisionGroups::new(BodyLayers::ENEMY, BodyLayers::PLAYER_ATTACK),
            ActiveCollisionTypes::all(), ActiveEvents::COLLISION_EVENTS,
        )).id();
        for _ in 0..4 { app.update(); }
        assert_eq!(app.world().get::<Health>(target).unwrap().current, 20);
        app.world_mut().get_mut::<Transform>(player).unwrap().translation.x = 100.;
        for _ in 0..12 { app.update(); }
        assert_eq!(app.world().get::<Health>(target).unwrap().current, 15);
    }

    #[test]
    fn heavy_landing_only_pulls_nearby_non_bosses() {
        use crate::map::{generation::MapResource, map::{Map, Room}};
        let mut app = App::new();
        app.insert_resource(MapResource::new(Map {
            rooms: vec![Room::new(bevy::prelude::IVec2::ZERO, 7)],
            bridges: vec![],
        })).add_systems(Update, heavy_landing);
        let mut build = PlayerCombat::default();
        build.grant(RunUpgrade::FlipFinisher);
        build.grant(RunUpgrade::HeavyLanding);
        app.world_mut().spawn((Transform::default(), ChargePhase {
            timer: Timer::from_seconds(0.48, TimerMode::Once),
            step: build.steps()[3], forward: Vec2::X,
        }, build));
        let [near, far, boss] = [40., 55., 30.].map(|x| app.world_mut()
            .spawn((crate::enemy::Enemy, Transform::from_xyz(x, 0., 0.))).id());
        app.world_mut().entity_mut(boss).insert(crate::boss::Boss);
        app.update();
        let pull = app.world().get::<EaseTo>(near).unwrap();
        assert!(pull.position.length() < 25. && pull.duration < 0.48);
        assert!(app.world().get::<EaseTo>(far).is_none());
        assert!(app.world().get::<EaseTo>(boss).is_none());
    }

    #[test]
    fn backblast_starts_a_chain_at_the_dash_origin_only_when_ready() {
        use crate::controller::{dash_ability, Controlled};
        use crate::player::{combat::{PlayerCombat, RunUpgrade}, PlayerActions};
        use crate::stats::MovementSpeed;
        use leafwing_input_manager::prelude::ActionState;

        let mut app = combat_app();
        app.add_systems(Update, dash_ability);
        let mut build = PlayerCombat::default();
        build.grant(RunUpgrade::Backblast);
        build.grant(RunUpgrade::SplitBell);
        let mut input = ActionState::default();
        input.press(&PlayerActions::Dash);
        let player = app.world_mut().spawn((
            Player, State::Idle, Direction::SOUTH, Controlled::default(), input,
            Transform::from_xyz(100., 0., world_z::PLAYER), build, Damage::new(20),
            Cooldown::new(650), MovementSpeed::new(36),
        )).id();
        let targets = [(100., 15), (130., 25)].map(|(x, hp)| {
            app.world_mut().spawn((
                crate::enemy::Enemy, Damageable, Health::new(hp),
                Transform::from_xyz(x, 0., 0.),
                RigidBody::KinematicPositionBased, Collider::ball(2.0),
                CollisionGroups::new(BodyLayers::ENEMY, BodyLayers::PLAYER_ATTACK),
                ActiveCollisionTypes::all(), ActiveEvents::COLLISION_EVENTS,
            )).id()
        });
        app.update();
        let mut bursts = app.world_mut().query::<&RelicBurst>();
        assert_eq!(bursts.iter(app.world()).count(), 0);
        app.world_mut().get_mut::<Cooldown>(player).unwrap().update(Duration::from_secs(1));
        app.update();
        assert_eq!(bursts.single(app.world()).unwrap().0, player);
        app.world_mut().get_mut::<Transform>(player).unwrap().translation.x = 200.;
        for _ in 0..10 {
            app.update();
        }
        assert_eq!(targets.map(|id| app.world().get::<Health>(id).unwrap().current), [0, 5]);
    }

    #[test]
    fn split_bell_only_chains_with_backblast_and_each_kill_rings_once() {
        use crate::player::combat::{PlayerCombat, RunUpgrade};
        for choir in [false, true] {
            let mut app = combat_app();
            let mut build = PlayerCombat::default();
            build.grant(RunUpgrade::SplitBell);
            if choir {
                build.grant(RunUpgrade::Backblast);
            }
            app.world_mut().spawn((
                Player, build, Damage::new(10),
                Transform::from_xyz(0., 0., world_z::PLAYER),
                ChargePhase {
                    timer: Timer::from_seconds(0.01, TimerMode::Once),
                    step: ComboStep::OPENING,
                    forward: Vec2::X,
                },
            ));
            // Two dagger victims overlap the middle enemy with their bursts.
            // Only a single ring from the middle enemy can reach the last one.
            let targets = [(12., 10), (13., 10), (41., 10), (70., 30)].map(|(x, hp)| {
                app.world_mut().spawn((
                    crate::enemy::Enemy, Damageable, Health::new(hp),
                    Transform::from_xyz(x, 0., 0.),
                    RigidBody::KinematicPositionBased, Collider::ball(2.0),
                    CollisionGroups::new(BodyLayers::ENEMY, BodyLayers::PLAYER_ATTACK),
                    ActiveCollisionTypes::all(), ActiveEvents::COLLISION_EVENTS,
                )).id()
            });
            for _ in 0..14 {
                app.update();
            }
            let remaining = targets.map(|id| app.world().get::<Health>(id).unwrap().current);
            assert_eq!(remaining, [0, 0, 0, if choir { 20 } else { 30 }]);
        }
    }

    #[test]
    fn raised_cut_checks_height_even_during_an_existing_xy_overlap() {
        let mut app = combat_app();
        let [below, grounded, above, behind] =
            [(12., -3.), (12., 0.), (12., 19.), (-2., 0.)].map(|(x, z)| {
                app.world_mut()
                    .spawn((
                        Damageable,
                        crate::enemy::EnemyKind::Maw,
                        Health::new(20),
                        Transform::from_xyz(x, 0., world_z::MAP + z),
                        RigidBody::KinematicPositionBased,
                        Collider::ball(1.0),
                        CollisionGroups::new(BodyLayers::ENEMY, BodyLayers::PLAYER_ATTACK),
                        ActiveCollisionTypes::all(),
                        ActiveEvents::COLLISION_EVENTS,
                    ))
                    .id()
            });
        app.world_mut().spawn((
            Player,
            Transform::from_xyz(0., 0., world_z::PLAYER)
                .with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
            State::Attacking(0),
            Damage::new(4),
            ChargePhase {
                timer: Timer::from_seconds(0.05, TimerMode::Once),
                step: ComboStep { active: 0.5, ..ComboStep::OPENING },
                forward: Vec2::X,
            },
        ));
        let health = |app: &App, target| app.world().get::<Health>(target).unwrap().current;
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(health(&app, below), 20);
        assert_eq!(health(&app, grounded), 16);
        assert_eq!(health(&app, above), 20);
        assert_eq!(health(&app, behind), 20);

        app.world_mut().get_mut::<Transform>(above).unwrap().translation.z = world_z::MAP;
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(health(&app, above), 16);
        assert_eq!(health(&app, grounded), 16);
    }

    #[test]
    fn dagger_combo_hits_once_per_swing_and_finisher_reaches_behind() {
        let mut app = combat_app();
        let forward = Vec2::X;
        let expected = (forward * 12.0).extend(DaggerSwing::LOCAL_Z);
        let rotation = Quat::from_rotation_x(FRAC_PI_2);
        let target = app
            .world_mut()
            .spawn((
                Damageable,
                Health::new(20),
                Transform::from_translation(expected.truncate().extend(0.0)),
                RigidBody::KinematicPositionBased,
                Collider::ball(4.0),
                CollisionGroups::new(BodyLayers::ENEMY, BodyLayers::PLAYER_ATTACK),
                ActiveCollisionTypes::all(),
                ActiveEvents::COLLISION_EVENTS,
            ))
            .id();
        let player = app
            .world_mut()
            .spawn((
                State::Attacking(0),
                Direction::SOUTH,
                Transform::from_xyz(0., 0., world_z::PLAYER).with_rotation(rotation),
                Player,
                Damage::new(4),
                CriticalHit {
                    chance: 1.0,
                    multiplier: 2.0,
                },
                Revenge {
                    amount: 10.0,
                    decay: 4.5,
                    active_decay: 8.0,
                    active: true,
                    total: 75.0,
                    ..bevy::prelude::default()
                },
                ChargePhase {
                    timer: Timer::from_seconds(0.05, TimerMode::Once),
                    step: ComboStep::OPENING,
                    forward,
                },
            ))
            .id();

        app.update();
        let world = app.world_mut();
        let mut hitboxes = world.query_filtered::<&Transform, With<Attack>>();
        let hitbox = hitboxes.single(world).unwrap();
        let actual = rotation * hitbox.translation;
        assert!(actual.abs_diff_eq(expected, 1e-5));
        let mut crits = world.query_filtered::<Entity, With<CriticalStrike>>();
        assert_eq!(crits.iter(world).count(), 1);

        app.update();
        assert_eq!(hitboxes.iter(app.world()).count(), 1);
        for _ in 0..8 {
            app.update();
        }
        assert_eq!(app.world().get::<Health>(target).unwrap().current, 8);
        assert_eq!(app.world().get::<Damage>(player).unwrap().amount, 4);
        assert_eq!(app.world().get::<Revenge>(player).unwrap().amount, 10.0);
        assert_eq!(hitboxes.iter(app.world()).count(), 0);
        assert_eq!(app.world().get::<State>(player), Some(&State::Idle));

        let behind = app
            .world_mut()
            .spawn((
                crate::enemy::Enemy,
                Damageable,
                Health::new(20),
                Transform::from_xyz(-20.0, 0.0, 0.0),
                RigidBody::KinematicPositionBased,
                Collider::ball(4.0),
                CollisionGroups::new(BodyLayers::ENEMY, BodyLayers::PLAYER_ATTACK),
                ActiveCollisionTypes::all(),
                ActiveEvents::COLLISION_EVENTS,
            ))
            .id();
        app.world_mut()
            .entity_mut(player)
            .remove::<EaseTo>()
            .insert((
                State::Attacking(3),
                ChargePhase {
                    timer: Timer::from_seconds(0.26, TimerMode::Once),
                    step: ComboStep {
                        pattern: StrikePattern::Flip { radius: 25.0 },
                        lunge: 0.0,
                        ..ComboStep::OPENING
                    },
                    forward,
                },
            ));
        app.update();
        assert_eq!(hitboxes.iter(app.world()).count(), 0);
        for _ in 0..10 {
            app.update();
        }

        assert_eq!(app.world().get::<Health>(behind).unwrap().current, 8);
        assert!(app.world().get::<EaseTo>(behind).unwrap().position.x < -20.0);
        assert!(app.world().get::<crate::enemy::Knockup>(behind).is_some());
        assert!(app.world().get::<EaseTo>(player).is_none());
        assert_eq!(app.world().get::<State>(player), Some(&State::Idle));
    }
}

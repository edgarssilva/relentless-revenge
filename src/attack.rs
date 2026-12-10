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
use bevy_rapier2d::prelude::CollisionGroups;
use bevy_rapier2d::prelude::{ActiveCollisionTypes, ActiveEvents, Collider, Sensor};

use turborand::{rng::Rng, TurboRand};

use crate::layers::local_z;
use crate::manifest::AttackData;
use crate::{
    collision::BodyLayers,
    movement::direction::Direction,
    movement::iso_mul,
    movement::movement::Velocity,
    state::State,
    stats::{Cooldown, CriticalHit, Damage, Revenge},
};

#[derive(Component)]
pub struct Attack;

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
    pub direction: Direction,
}

#[derive(Component, Clone, Reflect)]
#[component(storage = "SparseSet")]
pub struct ChargePhase(pub Timer, pub f32); // Timer, attackphase duration for spawning attack

#[derive(Component, Clone, Reflect)]
#[component(storage = "SparseSet")]
pub struct AttackPhase(pub Timer);

#[derive(Component, Clone, Reflect)]
#[component(storage = "SparseSet")]
pub struct RecoverPhase(pub Timer);

/*
pub fn attack_phase(_charge: f32, attack: f32, recover: f32) -> StateMachine {
    StateMachine::default()
        .trans::<ChargePhase, _>(
            done(Some(Done::Success)),
            AttackPhase(Timer::from_seconds(attack, TimerMode::Once)),
        )
        .trans::<AttackPhase, _>(
            done(Some(Done::Success)),
            RecoverPhase(Timer::from_seconds(recover, TimerMode::Once)),
        )
}
*/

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
    pub fn new(size: Vec2, duration: f32, damage: Damage, is_player_attack: bool) -> Self {
        let collision_groups = if is_player_attack {
            CollisionGroups::new(BodyLayers::PLAYER_ATTACK, BodyLayers::ENEMY)
        } else {
            CollisionGroups::new(BodyLayers::ENEMY_ATTACK, BodyLayers::PLAYER)
        };

        Self {
            attack: Attack,
            entities_hit: EntitiesHit(Vec::new()),
            collider: Collider::cuboid(size.x / 2., size.y / 2.),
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
        size: Vec2,
        duration: f32,
        damage: Damage,
        knockback: Knockback,
        is_player_attack: bool,
    ) -> Self {
        Self {
            attack: AttackBundle::new(size, duration, damage, is_player_attack),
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
            attack: AttackBundle::new(size, duration, damage, is_player_attack),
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
                *size / 2.,
                *duration,
                spawn_attack.damage,
                Knockback {
                    force: *knockback,
                    direction,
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

pub fn charge_phase_system(
    mut query: Query<(
        &mut ChargePhase,
        &Direction,
        &Damage,
        Option<&CriticalHit>,
        Option<&Revenge>,
        &Transform,
        Entity,
    )>,
    rng: bevy::prelude::Local<Rng>,
    time: Res<Time>,
    mut commands: Commands,
) {
    for (mut charge_phase, direction, damage, crit, revenge, transform, entity) in &mut query {
        charge_phase.0.tick(time.delta());
        if charge_phase.0.is_finished() {
            let forward = iso_mul(direction.vec()).normalize();
            let size = Vec2::new(24.0, 18.0);
            let swing = (forward * (size.x / 2.0)).extend(local_z::PLAYER_MELEE_ATTACK);
            let inverse = transform.rotation.inverse();
            let rage_multiplier = revenge.map_or(1.0, Revenge::multiplier);
            let critical_hit = crit.filter(|crit| rng.chance(crit.chance));
            let crit_multiplier = critical_hit.map_or(1.0, |crit| crit.multiplier);
            let damage = Damage::new(
                (damage.amount as f32 * rage_multiplier * crit_multiplier).round() as u32,
            );
            let mut attack = MeleeAttackBundle::new(
                inverse * swing,
                size,
                charge_phase.1,
                damage,
                Knockback {
                    force: 7.,
                    direction: *direction,
                },
                true,
            );
            attack.transform.rotation = inverse * Quat::from_rotation_z(forward.to_angle());

            commands
                .entity(entity)
                .remove::<ChargePhase>()
                .insert(AttackPhase(Timer::from_seconds(
                    charge_phase.1,
                    TimerMode::Once,
                )))
                .with_children(|children| {
                    let mut swing = children.spawn(attack);
                    if critical_hit.is_some() {
                        swing.insert(CriticalStrike);
                    }
                });
        }
    }
}

pub fn attack_phase_system(
    mut query: Query<(&mut AttackPhase, Entity)>,
    time: Res<Time>,
    mut commands: Commands,
) {
    for (mut attack_phase, entity) in query.iter_mut() {
        attack_phase.0.tick(time.delta());
        if attack_phase.0.is_finished() {
            commands
                .entity(entity)
                .remove::<AttackPhase>()
                .insert(RecoverPhase(Timer::from_seconds(0.18, TimerMode::Once)));
        }
    }
}

pub fn recover_phase_system(
    mut query: Query<(&mut RecoverPhase, &mut State, Entity)>,
    time: Res<Time>,
    mut commands: Commands,
) {
    for (mut recover_phase, mut state, entity) in query.iter_mut() {
        if recover_phase.0.is_finished() {
            state.set(State::Idle);
            commands
                .entity(entity)
                //.insert(Done::Success)
                //.remove::<StateMachine>()
                .remove::<RecoverPhase>();
        } else {
            recover_phase.0.tick(time.delta());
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

pub fn tick_cooldown(mut query: Query<&mut Cooldown>, time: Res<Time>) {
    for mut cooldown in query.iter_mut() {
        cooldown.update(time.delta());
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
        collision::damageable_collision, game_states::loading::GameAssets, player::Player,
        stats::Health,
    };

    #[test]
    fn melee_swing_hits_once_in_the_walk_direction_and_recovers() {
        let mut app = App::new();
        app.add_plugins((
            TransformPlugin,
            TimePlugin,
            RapierPhysicsPlugin::<NoUserData>::pixels_per_meter(100.0),
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            60,
        )))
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

        let expected = (iso_mul(-Vec2::Y).normalize() * 12.0).extend(local_z::PLAYER_MELEE_ATTACK);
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
                Transform::from_rotation(rotation),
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
                },
                ChargePhase(Timer::from_seconds(0.05, TimerMode::Once), 0.2),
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
        assert_eq!(app.world().get::<Revenge>(player).unwrap().amount, 11.2);
        assert_eq!(hitboxes.iter(app.world()).count(), 0);
        assert_eq!(app.world().get::<State>(player), Some(&State::Idle));
    }
}

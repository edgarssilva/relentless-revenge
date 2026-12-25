use bevy::ecs::hierarchy::ChildOf;
use bevy::ecs::message::MessageReader;
use bevy::prelude::*;
use bevy::time::TimerMode;
use bevy::{
    math::Vec3Swizzles,
    prelude::{App, Commands, Plugin, Query, Transform, With},
};
use bevy_rapier2d::{prelude::*, rapier::prelude::CollisionEventFlags};

use crate::attack::{CircularStrike, CriticalStrike, DaggerSwing, EntitiesHit};
use crate::enemy::{BodyContact, Elite, Enemy, EnemyKind, HitFlash, Knockup, MawState};
use crate::stats::{Blade, Revenge};
use crate::attack::RelicBurst;
use crate::player::combat::{PlayerCombat, RunUpgrade};
use crate::{
    attack::{Damageable, Knockback},
    boss::Boss,
    helper::Shake,
    rendering::impact::{Impact, Sparks},
    movement::easing::EaseTo,
    player::{dash::BoltStrike, Player, PlayerHit},
    stats::{Damage, Health, Level},
    GameState,
};

pub struct CollisionPlugin;

impl Plugin for CollisionPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(RapierPhysicsPlugin::<NoUserData>::pixels_per_meter(100.0))
            .add_plugins(RapierDebugRenderPlugin::default().disabled())
            .add_systems(
                Update,
                damageable_collision
                    .after(crate::rendering::cinematic::on_spawn)
                    .run_if(crate::rendering::cinematic::playing)
                    .run_if(in_state(GameState::InGame)),
            );
    }
}

#[derive(Copy, Clone)]
pub struct BodyLayers;

impl BodyLayers {
    pub const PLAYER: Group = Group::GROUP_1;
    pub const ENEMY: Group = Group::GROUP_2;
    pub const PLAYER_ATTACK: Group = Group::GROUP_3;
    pub const ENEMY_ATTACK: Group = Group::GROUP_4;
}

pub fn damageable_collision(
    mut events: MessageReader<CollisionEvent>,
    daggers: Query<(&GlobalTransform, &CollidingEntities, Entity), With<DaggerSwing>>,
    bodies: Query<(&Transform, Option<&EnemyKind>, Has<Elite>, Option<&Knockup>), With<Damageable>>,
    mut damage_query: Query<(
        &Damage,
        Option<&mut EntitiesHit>,
        Option<&Knockback>,
        Option<&ChildOf>,
        Option<&GlobalTransform>,
        Has<CriticalStrike>,
        Has<CircularStrike>,
        Option<&DaggerSwing>,
        Option<&RelicBurst>,
        Option<&crate::attack::Phantom>,
    )>,
    mut damageable_query: Query<
        (
            &mut Health,
            &Transform,
            Has<Enemy>,
            Has<Player>,
            Has<Boss>,
            Option<&MawState>,
            Option<&BodyContact>,
        ),
        With<Damageable>,
    >,
    mut player_query: Query<(Option<&mut Revenge>, &Damage, Option<&PlayerCombat>), With<Player>>,
    levels: Query<&Level, With<Player>>,
    mut camera_shake: Query<&mut Shake>,
    mut commands: Commands,
    mut player_hits: MessageWriter<PlayerHit>,
    mut lightning: MessageWriter<BoltStrike>,
) -> Result {
    let started = events.read().filter_map(|event| match *event {
        CollisionEvent::Started(a, b, flags)
            if !flags.contains(CollisionEventFlags::REMOVED)
                && !daggers.contains(a) && !daggers.contains(b) => Some((a, b)),
        _ => None,
    });

    // Rapier tracks XY overlap. Recheck height throughout the active swing:
    // a target may enter the blade's vertical range without moving in XY.
    let cuts = daggers.iter().flat_map(|(pose, overlaps, blade)| {
        let z = pose.translation().z;
        let bodies = &bodies;
        overlaps.iter().filter_map(move |target| {
            let (body, kind, elite, knockup) = bodies.get(target).ok()?;
            let base = body.translation.z + knockup.map_or(0.0, Knockup::height);
            // Bosses and other untyped damageables use the full body column.
            let heights = kind.map_or(Vec2::new(0.0, 22.75), |kind| kind.hurtbox_heights(elite));
            let intersects = base + heights.x <= z + DaggerSwing::HALF_HEIGHT
                && base + heights.y >= z - DaggerSwing::HALF_HEIGHT;
            intersects.then_some((blade, target))
        })
    });
    let mut bolts = 0;
    for (e1, e2) in started.chain(cuts) {
        //TODO: Check what to do when both entities have damage and damageable
        if let Some((damage_entity, damaged_entity)) = match (
            damage_query.contains(e1) && damageable_query.contains(e2),
            (damage_query.contains(e2) && damageable_query.contains(e1)),
        ) {
            (true, false) => Some((e1, e2)),
            (false, true) => Some((e2, e1)),
            _ => None,
        } {
            let (
                damage,
                entities_hit,
                knockback,
                child_of,
                hit_transform,
                critical,
                circular,
                swing,
                burst,
                phantom,
            ) = damage_query.get_mut(damage_entity).unwrap();

            if let Some(mut entities_hit) = entities_hit {
                if entities_hit.0.contains(&damaged_entity) {
                    continue;
                }
                entities_hit.0.push(damaged_entity);
            }

            let (mut health, transform, enemy, player, boss, maw, contact) =
                damageable_query.get_mut(damaged_entity).unwrap();

            let damage_dealt = health.damage(damage);
            // The flip belongs to the blue blade, so it lands with lightning.
            let flip = circular && burst.is_none();
            let blade = match swing {
                Some(swing) => swing.blade(),
                None if flip => Blade::Blue,
                None => Blade::Both,
            };
            if player && damage_dealt > 0 {
                player_hits.write(PlayerHit(damage_dealt));
            }

            let direction = knockback.and_then(|k| k.direction).unwrap_or_else(|| {
                hit_transform.map_or(Vec2::ZERO, |hit| {
                    (transform.translation.xy() - hit.translation().xy()).normalize_or_zero()
                })
            });
            if let Some(knockback) = knockback.filter(|knockback| {
                damage_dealt > 0
                    && !boss
                    && (critical
                        || knockback.direction.is_none()
                        || !maw.is_some_and(MawState::is_committed))
            }) {
                let position = transform.translation.xy();
                let new_pos = position + knockback.force * direction;
                if health.current > 0 {
                    if enemy && circular {
                        commands.entity(damaged_entity).try_insert(Knockup::new());
                    }
                    commands.get_entity(damaged_entity)?.insert(EaseTo::new(
                        new_pos,
                        EaseFunction::ExponentialOut,
                        if enemy { 0.18 } else { 0.5 },
                    ));
                }
            }

            let owner = burst.map(|b| b.0).or_else(|| phantom.map(|p| p.0)).or_else(|| child_of.map(ChildOf::parent));
            if let Some(owner) = owner {
                if let Ok((revenge, base, build)) = player_query.get_mut(owner) {
                    if let Some(mut revenge) = revenge {
                        revenge.record(damage_dealt, base, blade);
                    }
                    // Only the hit that took the last HP may ring this enemy.
                    if enemy && damage_dealt > 0 && health.current == 0
                        && build.is_some_and(|build| {
                            if burst.is_some() {
                                build.has(RunUpgrade::BellChoir)
                            } else {
                                build.has(RunUpgrade::SplitBell) && (circular || daggers.contains(damage_entity))
                            }
                        })
                    {
                        RelicBurst::spawn(&mut commands, owner, transform.translation.xy(), 32.0, *base);
                    }
                }
            }

            if damage_dealt > 0 && (enemy || boss) {
                let raging = player_query
                    .single()
                    .is_ok_and(|(rage, ..)| rage.is_some_and(|rage| rage.active));
                let duration = if critical { 0.20 } else { 0.10 };
                let tint: Sparks = if burst.is_some() {
                    |c| c.effects.relic_sparks
                } else if phantom.is_some() {
                    |c| c.blue_blade.sparks
                } else if swing.is_some_and(|s| s.revenge) || (flip && raging) {
                    |c| c.both_blades.sparks
                } else {
                    match blade {
                        Blade::Red => |c| c.red_blade.sparks,
                        Blade::Blue => |c| c.blue_blade.sparks,
                        Blade::Both => |c| c.both_blades.third_sparks,
                    }
                };
                commands.entity(damaged_entity).try_insert(HitFlash {
                    timer: Timer::from_seconds(duration, TimerMode::Once),
                    critical,
                });
                let (_, kind, elite, launch) = bodies.get(damaged_entity)?;
                let bounds = kind.map_or(Vec2::new(0.0, 22.75), |k| k.hurtbox_heights(elite));
                let height = bounds.x.midpoint(bounds.y) + launch.map_or(0.0, Knockup::height);
                if flip {
                    lightning.write(BoltStrike {
                        at: transform.translation + Vec3::Z * height,
                        wait: 0.03 * bolts as f32,
                    });
                    bolts += 1;
                }
                // A wide swing can clip an enemy beside the blade. Use the
                // attacker's position for the contact side, keeping knockback unchanged.
                let incoming = if phantom.is_some() {
                    hit_transform.map(|pose| pose.right().truncate())
                } else {
                    child_of
                        .and_then(|child| bodies.get(child.parent()).ok())
                        .map(|(source, ..)| (transform.translation - source.translation).xy())
                }
                .and_then(Vec2::try_normalize)
                .unwrap_or(direction);
                Impact::spawn(
                    &mut commands,
                    Some(damaged_entity),
                    transform.translation + Vec3::Z * height,
                    incoming,
                    contact.map_or(0.0, BodyContact::radius),
                    tint,
                    critical,
                );
                if let Ok(mut shake) = camera_shake.single_mut() {
                    let basic = player_query.single().ok().map(|(_, basic, _)| basic);
                    shake.add_damage(Shake::weigh(damage_dealt, basic), levels.single().map_or(1, |level| level.level));
                }
            }
        }
    }

    Ok(())
}

use bevy::ecs::hierarchy::ChildOf;
use bevy::ecs::message::MessageReader;
use bevy::prelude::*;
use bevy::time::TimerMode;
use bevy::{
    math::Vec3Swizzles,
    prelude::{App, Camera, Commands, Entity, Plugin, Query, Transform, With, Without},
};
use bevy_rapier2d::{prelude::*, rapier::prelude::CollisionEventFlags};
use std::time::Duration;

use crate::attack::{CircularStrike, CriticalStrike, EntitiesHit, Lifetime};
use crate::enemy::{Enemy, HitFlash, Knockup, MawState};
use crate::game_states::loading::GameAssets;
use crate::layers::world_z;
use crate::stats::Revenge;
use crate::{
    attack::{Breakable, Damageable, Knockback},
    boss::Boss,
    helper::{IsometricCameraFollow, Shake},
    movement::easing::{EaseFunction, EaseTo},
    player::{Player, PlayerHit},
    stats::{Damage, Health},
    GameState,
};

pub struct CollisionPlugin;

impl Plugin for CollisionPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(RapierPhysicsPlugin::<NoUserData>::pixels_per_meter(100.0))
            .add_plugins(RapierDebugRenderPlugin::default().disabled())
            .add_systems(
                Update,
                damageable_collision.run_if(in_state(GameState::InGame)),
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
    mut damage_query: Query<(
        &Damage,
        Option<&mut EntitiesHit>,
        Option<&Knockback>,
        Option<&mut Breakable>,
        Option<&ChildOf>,
        Option<&GlobalTransform>,
        Has<CriticalStrike>,
        Has<CircularStrike>,
    )>,
    mut damageable_query: Query<
        (
            &mut Health,
            &Transform,
            Has<Enemy>,
            Has<Player>,
            Has<Boss>,
            Option<&MawState>,
        ),
        With<Damageable>,
    >,
    mut player_query: Query<&mut Revenge, With<Player>>,
    camera_query: Query<Entity, (With<Camera>, With<IsometricCameraFollow>)>,
    mut commands: Commands,
    mut player_hits: MessageWriter<PlayerHit>,
    game_assets: Res<GameAssets>,
) -> Result {
    for e in events.read() {
        let (e1, e2, started, flags) = match e {
            CollisionEvent::Started(e1, e2, flags) => (e1, e2, true, flags),
            CollisionEvent::Stopped(e1, e2, flags) => (e1, e2, false, flags),
        };

        //If entity removed from world, don't handle collision
        if !started || *flags == CollisionEventFlags::REMOVED {
            continue;
        }

        //TODO: Check what to do when both entities have damage and damageable
        if let Some((damage_entity, damaged_entity)) = match (
            damage_query.contains(*e1) && damageable_query.contains(*e2),
            (damage_query.contains(*e2) && damageable_query.contains(*e1)),
        ) {
            (true, false) => Some((*e1, *e2)),
            (false, true) => Some((*e2, *e1)),
            _ => None,
        } {
            let (
                damage,
                entities_hit,
                knockback,
                breakable,
                child_of,
                hit_transform,
                critical,
                circular,
            ) = damage_query.get_mut(damage_entity).unwrap();

            if let Some(mut entities_hit) = entities_hit {
                if entities_hit.0.contains(&damaged_entity) {
                    continue;
                } else {
                    entities_hit.0.push(damaged_entity);
                }
            }

            let (mut health, transform, enemy, player, boss, maw) =
                damageable_query.get_mut(damaged_entity).unwrap();

            let damage_dealt = health.damage(damage);
            if player && damage_dealt > 0 {
                player_hits.write(PlayerHit(damage_dealt));
            }

            //TODO: Handle on separate system
            if let Some(mut breakable) = breakable {
                if breakable.0 > 0 {
                    breakable.0 -= 1;
                }
            }

            if let Some(knockback) = knockback.filter(|knockback| {
                damage_dealt > 0
                    && !boss
                    && (critical
                        || knockback.direction.is_none()
                        || !maw.is_some_and(MawState::is_committed))
            }) {
                let position = transform.translation.xy();
                let direction = knockback.direction.unwrap_or_else(|| {
                    hit_transform.map_or(Vec2::ZERO, |hit| {
                        (position - hit.translation().xy()).normalize_or_zero()
                    })
                });
                let new_pos = position + knockback.force * direction;
                if health.current > 0 {
                    if enemy && circular {
                        commands.entity(damaged_entity).try_insert(Knockup::new());
                    }
                    commands.get_entity(damaged_entity)?.insert(EaseTo::new(
                        new_pos,
                        EaseFunction::EaseOutExpo,
                        if enemy { 0.18 } else { 0.5 },
                    ));
                }
            }

            if let Some(child_of) = child_of {
                if let Ok(mut revenge) = player_query.get_mut(child_of.0) {
                    revenge.record_damage(damage_dealt);
                }
            }

            if damage_dealt > 0 && (enemy || boss) {
                let (duration, strength) = if critical { (0.20, 1.15) } else { (0.10, 0.55) };
                commands.entity(damaged_entity).try_insert(HitFlash {
                    timer: Timer::from_seconds(duration, TimerMode::Once),
                    critical,
                });
                if let Ok(camera) = camera_query.single() {
                    commands.entity(camera).insert(Shake { duration, strength });
                }
            }

            /*
            //TODO: Move this into a separate system using events
            commands.spawn((
                Text::new(format!("-{}", damage.amount)),
                TextLayout::new_with_justify(Justify::Center),
                TextColor(Color::WHITE),
                TextFont {
                    font: game_assets.font.clone(),
                    font_size: Px(12.0),
                    ..default()
                },
                Transform::from_translation(
                    transform.translation.xy().extend(world_z::FLOATING_TEXT),
                ),
                EaseTo::new(
                    transform.translation.xy() + Vec2::new(0., 20.),
                    EaseFunction::EaseOutExpo,
                    1.,
                ),
                Lifetime(Timer::new(Duration::from_secs_f32(1.), TimerMode::Once)),
            ));
            */
        }
    }

    Ok(())
}

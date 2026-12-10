use bevy::ecs::hierarchy::Children;
use bevy::ecs::message::{Message, MessageReader, MessageWriter};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::input::ButtonInput;
use bevy::prelude::{in_state, info, warn, Query, Transform, Update, With, Without};
use bevy::{
    math::Vec2,
    prelude::{App, Commands, Entity, KeyCode, Plugin, Res, ResMut, Resource},
};
use leafwing_manifest::manifest::Manifest;
use turborand::rng::Rng;
use turborand::TurboRand;

use crate::attack::{Attack, AttackPhase, ChargePhase, RecoverPhase};
use crate::boss::BossBundle;
use crate::controller::Controlled;
use crate::game_states::ingame::InGameSet;
use crate::helper::IsometricCameraFollow;
//use crate::enemy::state_machine::Idle;
use crate::layers::world_z;
use crate::manifest::boss::BossManifest;
use crate::manifest::enemy::EnemyManifest;
use crate::manifest::floor::{DomainData, DomainManifest};
use crate::map::generation::{build_3d_map_system, open_level_portal, MapResource};
use crate::map::map::generate_map;
use crate::map::walkable::{restrict_movement, travel_through_portal};
use crate::movement::{easing::EaseTo, movement::Velocity};
use crate::pickup::{spawn_pickups, Pickup};
use crate::player::Player;
use crate::rendering::ToonMaterial;
use crate::state::State;
use crate::{enemy::EnemyKind, GameState};
use bevy::asset::{AssetServer, Assets};

#[derive(Default, Resource)]
pub struct FloorResource {
    pub floor: u32,
    pub domain: Option<DomainData>,
    pub enemies: Vec<Entity>,
    pub boss: Option<Entity>,
}

//Floor Generation Events
#[derive(Message)]
pub struct GenerateFloorMessage {
    pub seed: u64,
}

#[derive(Message)]
pub struct SpawnFloorEntitiesMessage {
    pub spawnable_pos: Vec<Vec2>,
    pub player_pos: Vec2,
    pub portal_pos: Vec2,
}

//Floor Clearing Events
#[derive(Message)]
pub struct EnemyKilledMessage(pub Entity); // Entity killed

//TODO: This two can be made events, and observed
#[derive(Message)]
pub struct FloorClearedMessage; // All enemies killed

#[derive(Message)]
pub struct TriggerNextFloorMessage; // Player triggered next level

pub struct FloorPlugin;

impl Plugin for FloorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FloorResource>()
            .init_resource::<MapResource>()
            .add_message::<GenerateFloorMessage>()
            .add_message::<SpawnFloorEntitiesMessage>()
            .add_message::<EnemyKilledMessage>()
            .add_message::<FloorClearedMessage>()
            .add_message::<TriggerNextFloorMessage>()
            .add_systems(
                Update,
                (
                    keymap_generate,
                    generate_floor,
                    build_3d_map_system,
                    move_player,
                    spawn_enemies,
                    spawn_boss,
                )
                    .chain()
                    .before(InGameSet::Normal)
                    .run_if(in_state(GameState::InGame)),
            )
            .add_systems(
                Update,
                (
                    spawn_pickups.before(enemy_killed),
                    enemy_killed,
                    open_level_portal,
                    travel_through_portal,
                    restrict_movement,
                )
                    .after(InGameSet::Normal)
                    .before(InGameSet::Post)
                    .run_if(in_state(GameState::InGame)),
            );
    }
}

fn keymap_generate(
    keys: Res<ButtonInput<KeyCode>>,
    mut writer: MessageWriter<TriggerNextFloorMessage>,
) {
    if keys.just_pressed(KeyCode::ControlLeft) {
        writer.write(TriggerNextFloorMessage);
    }
}

fn generate_floor(
    mut requests: MessageReader<TriggerNextFloorMessage>,
    mut writer: MessageWriter<GenerateFloorMessage>,
    mut floor: ResMut<FloorResource>,
    mut map: ResMut<MapResource>,
    domain_manifest: Res<DomainManifest>,
    pickups: Query<Entity, With<Pickup>>,
    mut commands: Commands,
) {
    if requests.is_empty() {
        return;
    }
    requests.clear();

    let next_floor = floor.floor + 1;
    let Some(domain) = domain_manifest
        .domains
        .values()
        .find(|domain| (domain.floors.0..=domain.floors.1).contains(&next_floor))
    else {
        warn!("No domain configured for floor {next_floor}; keeping the current floor");
        return;
    };

    let seed = Rng::new().u64(..);
    *map = MapResource::new(generate_map(domain, seed));
    let boss = floor.boss.take();
    for entity in floor.enemies.drain(..).chain(boss) {
        commands.entity(entity).try_despawn();
    }
    for pickup in &pickups {
        commands.entity(pickup).try_despawn();
    }
    floor.floor = next_floor;
    floor.domain = Some(domain.clone());
    writer.write(GenerateFloorMessage { seed });
    info!(
        "Generated floor {next_floor} ({}) with seed {seed}",
        domain.name
    );
}

fn move_player(
    mut players: Query<
        (
            Entity,
            &mut Transform,
            &mut Controlled,
            &mut State,
            Option<&Children>,
        ),
        (With<Player>, Without<IsometricCameraFollow>),
    >,
    mut cameras: Query<(&mut Transform, &IsometricCameraFollow), Without<Player>>,
    attacks: Query<(), With<Attack>>,
    mut events: MessageReader<SpawnFloorEntitiesMessage>,
    mut commands: Commands,
) {
    if let (Some(floor), Ok((entity, mut transform, mut controlled, mut state, children))) =
        (events.read().last(), players.single_mut())
    {
        transform.translation = floor.player_pos.extend(world_z::PLAYER);
        controlled.move_to = None;
        state.set(State::Idle);
        commands
            .entity(entity)
            .remove::<(EaseTo, Velocity, ChargePhase, AttackPhase, RecoverPhase)>();
        for child in children
            .into_iter()
            .flatten()
            .copied()
            .filter(|child| attacks.contains(*child))
        {
            commands.entity(child).try_despawn();
        }
        for (mut camera, follow) in &mut cameras {
            camera.translation = transform.translation + follow.offset;
        }
    }
}

fn spawn_boss(
    mut commands: Commands,
    boss_manifest: Res<BossManifest>,
    mut floor: ResMut<FloorResource>,
    mut event: MessageReader<SpawnFloorEntitiesMessage>,
) {
    for e in event.read() {
        if let Some(domain) = &floor.domain {
            if domain.floors.1 != floor.floor {
                return;
            }

            if let Some(boss) = boss_manifest.get_by_name(domain.boss.clone()) {
                floor.boss = Some(
                    commands
                        .spawn(BossBundle::new(boss, e.portal_pos.extend(world_z::ENEMY)))
                        //.insert(Idle)
                        .id(),
                );
            }
        }
    }
}

fn spawn_enemies(
    mut commands: Commands,
    manifest: Res<EnemyManifest>,
    mut floor: ResMut<FloorResource>,
    mut events: MessageReader<SpawnFloorEntitiesMessage>,
    assets: Res<AssetServer>,
    mut materials: ResMut<Assets<ToonMaterial>>,
) {
    let (Some(event), Some(domain)) = (events.read().last(), floor.domain.as_ref()) else {
        return;
    };
    if domain.floors.1 == floor.floor {
        return;
    }

    let roster = domain
        .enemies
        .iter()
        .filter_map(|(weight, name)| {
            let kind = EnemyKind::from_name(name)?;
            let data = manifest.get_by_name(name.as_str())?;
            (*weight > 0).then(|| (*weight, data, kind.load(&assets, &mut materials)))
        })
        .collect::<Vec<_>>();
    let total_weight = roster.iter().map(|(weight, _, _)| *weight).sum::<u32>();
    if total_weight == 0 {
        return;
    }

    let mut positions = event.spawnable_pos.clone();
    positions.sort_unstable_by_key(|pos| {
        let distance = pos.distance_squared(event.player_pos);
        // Keep the first group in view, with space for the player to approach it.
        (
            distance < 400.0,
            distance as u32,
            pos.x as i32,
            pos.y as i32,
        )
    });

    let rand = Rng::new();
    let count = rand.u32(domain.enemies_count.0..=domain.enemies_count.1);
    for (index, position) in positions.into_iter().take(count as usize).enumerate() {
        // Show each available model before repeating any type by its configured weight.
        let entry = roster.get(index).or_else(|| {
            let mut pick = rand.u32(0..total_weight);
            roster.iter().find(|(weight, _, _)| {
                if pick < *weight {
                    true
                } else {
                    pick -= *weight;
                    false
                }
            })
        });
        if let Some((_, data, model)) = entry {
            let entity = model.spawn(&mut commands, data, position, event.player_pos);
            floor.enemies.push(entity);
        }
    }
}

fn enemy_killed(
    mut event: MessageReader<EnemyKilledMessage>,
    mut level: ResMut<FloorResource>,
    mut portal_writer: MessageWriter<FloorClearedMessage>,
    mut commands: Commands,
) {
    for killed in event.read() {
        level.enemies.retain(|e| *e != killed.0);

        //        commands.entity(killed.0).despawn_recursive();
        if let Ok(mut ec) = commands.get_entity(killed.0) {
            ec.despawn();
        }

        if level.enemies.is_empty() {
            portal_writer.write(FloorClearedMessage);
        }
    }
}

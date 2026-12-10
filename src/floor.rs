use bevy::ecs::hierarchy::Children;
use bevy::ecs::message::{Message, MessageReader, MessageWriter};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::input::ButtonInput;
use bevy::prelude::{in_state, info, warn, IVec2, Query, Transform, Update, With, Without};
use bevy::{
    math::Vec2,
    prelude::{App, Commands, Entity, KeyCode, Mesh, Plugin, Res, ResMut, Resource},
};
use leafwing_manifest::manifest::Manifest;
use turborand::rng::Rng;
use turborand::TurboRand;

use crate::attack::{Attack, AttackPhase, ChargePhase, RecoverPhase};
use crate::boss::{spawn_slime, Boss};
use crate::controller::{Combo, Controlled, DASH_DISTANCE};
use crate::game_states::ingame::InGameSet;
use crate::helper::IsometricCameraFollow;
//use crate::enemy::state_machine::Idle;
use crate::layers::world_z;
use crate::manifest::boss::BossManifest;
use crate::manifest::enemy::EnemyManifest;
use crate::manifest::floor::{DomainData, DomainManifest};
use crate::manifest::player::PlayerManifest;
use crate::map::generation::{build_3d_map_system, open_level_portal, MapResource};
use crate::map::map::{generate_map, Map, Room};
use crate::map::walkable::{restrict_movement, travel_through_portal, PortalProgress};
use crate::movement::{easing::EaseTo, movement::Velocity};
use crate::pickup::{spawn_pickups, Pickup};
use crate::player::{
    combat::{PlayerCombat, RunUpgrade},
    dash::{DashAfterimage, DashStrike},
    spawn_player_entity, Player,
};
use crate::rendering::ToonMaterial;
use crate::state::State;
use crate::stats::{CriticalHit, Health, XP};
use crate::{
    enemy::{EnemyKind, EyeBolt},
    GameState,
};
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
    pub spawn_rooms: Vec<Vec<Vec2>>,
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
pub(crate) struct BossDefeated {
    pub unlocked_dash: bool,
}

#[derive(Message)]
pub struct TriggerNextFloorMessage; // Player triggered next level

#[derive(Resource)]
pub(crate) struct CombatPlaytest(pub bool);

impl CombatPlaytest {
    pub fn enabled(playtest: Res<Self>) -> bool {
        playtest.0
    }

    pub fn disabled(playtest: Res<Self>) -> bool {
        !playtest.0
    }
}

pub struct FloorPlugin;

impl Plugin for FloorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FloorResource>()
            .init_resource::<MapResource>()
            .init_resource::<PortalProgress>()
            .insert_resource(CombatPlaytest(
                std::env::args_os().any(|arg| arg == "--combat-playtest"),
            ))
            .add_message::<GenerateFloorMessage>()
            .add_message::<SpawnFloorEntitiesMessage>()
            .add_message::<EnemyKilledMessage>()
            .add_message::<FloorClearedMessage>()
            .add_message::<TriggerNextFloorMessage>()
            .add_message::<BossDefeated>()
            .add_systems(
                Update,
                (
                    keymap_generate.run_if(CombatPlaytest::disabled),
                    playtest_keys.run_if(CombatPlaytest::enabled),
                    generate_floor,
                    reset_playtest_player.run_if(CombatPlaytest::enabled),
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
                    travel_through_portal.after(restrict_movement),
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

fn playtest_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut requests: MessageWriter<TriggerNextFloorMessage>,
    mut players: Query<&mut PlayerCombat, With<Player>>,
) {
    if keys.just_pressed(KeyCode::F5) {
        requests.write(TriggerNextFloorMessage);
    } else if keys.just_pressed(KeyCode::F6) {
        if let Ok(mut combat) = players.single_mut() {
            combat.grant(RunUpgrade::FlipFinisher);
        }
    }
}

fn reset_playtest_player(
    mut generated: MessageReader<GenerateFloorMessage>,
    players: Query<Entity, With<Player>>,
    attacks: Query<Entity, (With<Attack>, Without<Player>)>,
    assets: Res<AssetServer>,
    manifest: Res<PlayerManifest>,
    mut commands: Commands,
) {
    if generated.read().last().is_none() {
        return;
    }
    for entity in players.iter().chain(attacks.iter()) {
        commands.entity(entity).try_despawn();
    }
    // Remove random critical hits so both loadouts see comparable encounters.
    let player = spawn_player_entity(&mut commands, &assets, &manifest);
    commands.entity(player).insert(CriticalHit {
        chance: 0.0,
        multiplier: manifest.player_data.crit_multiplier,
    });
}

fn generate_floor(
    mut requests: MessageReader<TriggerNextFloorMessage>,
    mut writer: MessageWriter<GenerateFloorMessage>,
    mut floor: ResMut<FloorResource>,
    mut map: ResMut<MapResource>,
    mut portal: ResMut<PortalProgress>,
    domain_manifest: Res<DomainManifest>,
    playtest: Res<CombatPlaytest>,
    pickups: Query<Entity, With<Pickup>>,
    effects: Query<Entity, bevy::prelude::Or<(With<EyeBolt>, With<DashAfterimage>)>>,
    mut commands: Commands,
) {
    if requests.is_empty() {
        return;
    }
    requests.clear();
    if portal.boss_locked {
        return;
    }

    let next_floor = if playtest.0 { 1 } else { floor.floor + 1 };
    let Some(domain) = domain_manifest
        .domains
        .values()
        .find(|domain| (domain.floors.0..=domain.floors.1).contains(&next_floor))
    else {
        warn!("No domain configured for floor {next_floor}; keeping the current floor");
        return;
    };

    let is_boss_floor = !playtest.0 && domain.floors.1 == next_floor;
    let (blueprint, seed) = if playtest.0 || is_boss_floor {
        (
            Map {
                rooms: vec![Room::new(IVec2::new(8, 8), 5)],
                bridges: Vec::new(),
            },
            1,
        )
    } else {
        let seed = Rng::new().u64(..);
        (generate_map(domain, seed), seed)
    };
    *map = MapResource::new(blueprint);
    let has_next_floor = !playtest.0
        && domain_manifest
            .domains
            .values()
            .any(|entry| (entry.floors.0..=entry.floors.1).contains(&(next_floor + 1)));
    *portal = PortalProgress::new(if has_next_floor {
        map.exit_position()
    } else {
        None
    });
    portal.boss_locked = is_boss_floor;
    let boss = floor.boss.take();
    for entity in floor.enemies.drain(..).chain(boss) {
        commands.entity(entity).try_despawn();
    }
    for entity in pickups.iter().chain(effects.iter()) {
        commands.entity(entity).try_despawn();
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
        commands.entity(entity).remove::<(
            EaseTo,
            Velocity,
            ChargePhase,
            AttackPhase,
            RecoverPhase,
            DashStrike,
        )>();
        commands.entity(entity).insert(Combo::default());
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
    mut portal: ResMut<PortalProgress>,
    mut events: MessageReader<SpawnFloorEntitiesMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
) {
    let (Some(event), Some(domain)) = (events.read().last(), floor.domain.as_ref()) else {
        return;
    };
    if !portal.boss_locked {
        return;
    }
    if let Some(data) = boss_manifest.get_by_name(domain.boss.clone()) {
        floor.boss = Some(spawn_slime(
            &mut commands,
            &mut meshes,
            &mut materials,
            data,
            event.portal_pos + Vec2::Y * 12.0,
        ));
    } else {
        warn!("No boss data for {}", domain.boss);
        portal.boss_locked = false;
    }
}

pub(crate) fn resolve_boss_defeat(
    mut floor: ResMut<FloorResource>,
    mut portal: ResMut<PortalProgress>,
    bosses: Query<(&Health, &XP), With<Boss>>,
    mut players: Query<(&Health, &mut PlayerCombat, &mut XP), (With<Player>, Without<Boss>)>,
    bolts: Query<Entity, With<EyeBolt>>,
    mut defeated: MessageWriter<BossDefeated>,
    mut commands: Commands,
) {
    let Some(boss) = floor.boss else { return };
    let Ok((health, reward)) = bosses.get(boss) else {
        return;
    };
    if health.current > 0 {
        return;
    }
    let Ok((player_health, mut combat, mut xp)) = players.single_mut() else {
        return;
    };
    if player_health.current == 0 {
        return;
    }

    let unlocked_dash = !combat.has_damaging_dash();
    combat.grant(RunUpgrade::DamagingDash);
    xp.amount = xp.amount.saturating_add(reward.amount);
    floor.boss = None;
    portal.boss_locked = false;
    for entity in bolts.iter().chain(std::iter::once(boss)) {
        commands.entity(entity).try_despawn();
    }
    defeated.write(BossDefeated { unlocked_dash });
}

fn spawn_enemies(
    mut commands: Commands,
    manifest: Res<EnemyManifest>,
    mut floor: ResMut<FloorResource>,
    mut events: MessageReader<SpawnFloorEntitiesMessage>,
    assets: Res<AssetServer>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    playtest: Res<CombatPlaytest>,
    map: Res<MapResource>,
) {
    let (Some(event), Some(domain)) = (events.read().last(), floor.domain.as_ref()) else {
        return;
    };
    if domain.floors.1 == floor.floor {
        return;
    }

    if playtest.0 {
        for (name, offset, health) in [
            ("Maw Crawler", Vec2::new(0.0, -30.0), 135),
            ("Sporeling", Vec2::new(-32.0, 0.0), 75),
            ("Flying Eye", Vec2::new(-20.0, 20.0), 85),
        ] {
            if let (Some(kind), Some(data)) =
                (EnemyKind::from_name(name), manifest.get_by_name(name))
            {
                let entity = kind.load(&assets, &mut materials).spawn(
                    &mut commands,
                    data,
                    event.player_pos + offset,
                    event.player_pos,
                );
                // Keep a target alive long enough to compare a full combo.
                commands.entity(entity).insert(Health::new(health));
                floor.enemies.push(entity);
            }
        }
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

    let rand = Rng::new();
    let count = rand.u32(domain.enemies_count.0..=domain.enemies_count.1);
    let mut rooms = event.spawn_rooms.clone();
    let sporeling = roster.iter().find(|(_, data, _)| data.name == "Sporeling");
    let after_boss = floor.floor > 1 && floor.floor == domain.floors.0;
    for room in &mut rooms {
        room.retain(|position| position.distance_squared(event.player_pos) >= 38.0_f32.powi(2));
    }
    let mut opening_pack = Vec::new();
    if let Some(entrance) = rooms.first_mut() {
        if after_boss && sporeling.is_some() {
            let from = event.player_pos;
            for direction in 0..8 {
                let heading = Vec2::from_angle(direction as f32 * std::f32::consts::FRAC_PI_4);
                let pack: Vec<_> = entrance
                    .iter()
                    .copied()
                    .filter(|&position| {
                        let offset = position - from;
                        offset.dot(heading) > 0.0
                            && offset.perp_dot(heading).abs() <= 2.0
                            && offset.length_squared() <= DASH_DISTANCE.powi(2)
                            && map.clip_player_move(from, position) == position
                    })
                    .take(2)
                    .collect();
                if pack.len() > opening_pack.len() {
                    opening_pack = pack;
                }
                if opening_pack.len() == 2 {
                    break;
                }
            }
        }
        // Keep the spawn area quiet. The post-boss pack takes the entrance slots.
        entrance.sort_unstable_by(|a, b| {
            b.distance_squared(event.player_pos)
                .total_cmp(&a.distance_squared(event.player_pos))
        });
        entrance.truncate(usize::from(opening_pack.is_empty()));
    }
    for room in &mut rooms {
        rand.shuffle(room);
    }
    let priority_count = opening_pack.len().min(count as usize);
    let remaining = spread_spawns(rooms, count as usize - priority_count);
    for (index, position) in opening_pack
        .into_iter()
        .take(priority_count)
        .chain(remaining)
        .enumerate()
    {
        // Seed the opening pack after the boss with easy targets for the new dash.
        let entry = if index < priority_count {
            sporeling
        } else {
            roster.get(index - priority_count)
        };
        let entry = entry.or_else(|| {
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

fn spread_spawns(mut rooms: Vec<Vec<Vec2>>, count: usize) -> Vec<Vec2> {
    let mut positions = Vec::new();
    // Give the rooms beyond the entrance first pick on each pass.
    if !rooms.is_empty() {
        rooms.rotate_left(1);
    }
    while positions.len() < count {
        let before = positions.len();
        positions.extend(rooms.iter_mut().filter_map(Vec::pop).take(count - before));
        if positions.len() == before {
            break;
        }
    }
    positions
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defeating_boss_grants_dash_and_opens_exit_once() {
        use bevy::prelude::*;
        let mut app = App::new();
        let boss = app
            .world_mut()
            .spawn((Boss, Health::new(1), XP::new(1500)))
            .id();
        let player = app
            .world_mut()
            .spawn((
                Player,
                Health::new(100),
                XP::new(0),
                PlayerCombat::default(),
            ))
            .id();
        let mut portal = PortalProgress::new(Some(Vec2::ZERO));
        portal.boss_locked = true;
        app.insert_resource(FloorResource {
            floor: 5,
            boss: Some(boss),
            ..default()
        })
        .insert_resource(portal)
        .add_message::<BossDefeated>()
        .add_systems(Update, resolve_boss_defeat);

        app.update();
        assert!(app.world().resource::<PortalProgress>().boss_locked);
        assert!(!app
            .world()
            .get::<PlayerCombat>(player)
            .unwrap()
            .has_damaging_dash());

        app.world_mut().get_mut::<Health>(boss).unwrap().current = 0;
        app.update();
        app.update();

        assert!(!app.world().resource::<PortalProgress>().boss_locked);
        assert!(app
            .world()
            .get::<PlayerCombat>(player)
            .unwrap()
            .has_damaging_dash());
        assert_eq!(app.world().get::<XP>(player).unwrap().amount, 1500);
        assert!(app.world().get::<Boss>(boss).is_none());
        let messages = app.world().resource::<Messages<BossDefeated>>();
        assert_eq!(messages.get_cursor().read(messages).count(), 1);
    }

    #[test]
    fn enemy_spawns_reach_later_rooms_before_repeating_the_entrance() {
        let entrance = vec![Vec2::new(1.0, 0.0), Vec2::new(2.0, 0.0)];
        let middle = vec![Vec2::new(10.0, 0.0), Vec2::new(11.0, 0.0)];
        let exit = vec![Vec2::new(20.0, 0.0)];
        let rooms = vec![entrance, middle, exit];
        let positions = spread_spawns(rooms.clone(), 4);

        assert_eq!(
            positions,
            [
                Vec2::new(11.0, 0.0),
                Vec2::new(20.0, 0.0),
                Vec2::new(2.0, 0.0),
                Vec2::new(10.0, 0.0),
            ]
        );
        assert_eq!(spread_spawns(rooms, 10).len(), 5);
    }
}

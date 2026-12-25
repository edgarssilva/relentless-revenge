use bevy::ecs::hierarchy::Children;
use bevy::ecs::message::{Message, MessageReader, MessageWriter};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::input::ButtonInput;
use bevy::prelude::{in_state, In, info, warn, IVec2, Query, Transform, Update, With, Without};
use bevy::{
    math::Vec2,
    prelude::{App, Commands, Entity, KeyCode, Mesh, Plugin, Res, ResMut, Resource},
};
use leafwing_manifest::manifest::Manifest;
use turborand::rng::Rng;
use turborand::{SeededCore, TurboRand};

use crate::attack::{Attack, AttackPhase, ChargePhase, RecoverPhase};
use crate::boss::{spawn_slime, Boss, BossKind, HookReady};
use crate::controller::{Combo, Controlled, DASH_DISTANCE};
use crate::drops::Drop;
use crate::game_states::ingame::InGameSet;
use crate::helper::IsometricCameraFollow;
use crate::layers::world_z;
use crate::manifest::boss::BossManifest;
use crate::manifest::enemy::EnemyManifest;
use crate::manifest::floor::{DomainData, DomainManifest, EnemyRegion};
use crate::manifest::player::PlayerManifest;
use crate::map::generation::{build_3d_map_system, MapResource};
use crate::map::map::{generate_map, Map, Room};
use crate::map::walkable::{restrict_movement, travel_through_portal, PortalProgress};
use crate::movement::easing::EaseTo;
use crate::pickup::{spawn_pickups, Pickup};
use crate::player::powers;
use crate::player::{
    combat::{PlayerCombat, RunUpgrade},
    dash::DashStrike,
    items::{Item, Items},
    spawn_player_entity, Player,
};
use crate::progression::pick::Piece;
use crate::rendering::{cinematic, ToonMaterial};
use crate::state::State;
use crate::stats::{CriticalHit, Damage, Health, Revenge, XP};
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
    pub(crate) opening_boss: BossKind,
    /// Powers he can still take on this floor, once the portal is open.
    pub(crate) pending_relics: u8,
    pub(crate) relic_offer: Vec<Piece>,
    /// What elites left behind. It does not follow him down.
    pub(crate) drops: Vec<Drop>,
}

/// A power waits at the portal of these floors. Each boss he beat before adds one more.
const RELIC_FLOORS: [u32; 6] = [1, 3, 6, 8, 11, 15];
/// Share of max health he gets back on a boss floor, so the fight decides and not the walk there.
const BOSS_REST: f32 = 0.3;

//Floor Generation Events
#[derive(Message)]
pub struct GenerateFloorMessage {
    pub seed: u64,
}

#[derive(Message)]
pub struct SpawnFloorEntitiesMessage {
    pub seed: u64,
    pub spawn_rooms: Vec<Vec<Vec2>>,
    pub player_pos: Vec2,
    pub portal_pos: Vec2,
    pub palette: crate::manifest::floor::EnemyPalette,
    pub kiln_heat: f32,
}

//Floor Clearing Events
#[derive(Message)]
pub struct EnemyKilledMessage(pub Entity); // Entity killed

#[derive(Message)]
pub(crate) struct BossDefeated {
    pub kind: BossKind,
    pub unlocked: bool,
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
        cinematic::register(app);
        let playground = std::env::args_os().any(|arg| arg == "--playground");
        if playground {
            crate::playground::register(app);
        }
        app.init_resource::<powers::PowerPanel>()
            .configure_sets(Update, InGameSet::Normal.run_if(powers::closed))
            .configure_sets(Update, InGameSet::Post.run_if(powers::closed))
            .add_systems(bevy::prelude::OnEnter(GameState::InGame), powers::spawn.run_if(CombatPlaytest::enabled))
            .init_resource::<FloorResource>()
            .init_resource::<MapResource>()
            .init_resource::<PortalProgress>()
            .insert_resource(CombatPlaytest(
                playground || std::env::args_os().any(|arg| arg == "--combat-playtest"),
            ))
            .add_message::<GenerateFloorMessage>()
            .add_message::<SpawnFloorEntitiesMessage>()
            .add_message::<EnemyKilledMessage>()
            .add_message::<TriggerNextFloorMessage>()
            .add_message::<BossDefeated>()
            .add_systems(
                Update,
                (
                    cinematic::tick,
                    keymap_generate
                        .run_if(CombatPlaytest::disabled)
                        .run_if(cinematic::playing),
                    powers::update.run_if(CombatPlaytest::enabled).run_if(crate::progression::menu::unpaused),
                    playtest_keys.run_if(CombatPlaytest::enabled).run_if(crate::progression::menu::unpaused).run_if(powers::closed),
                    generate_floor,
                    reset_playtest_player.run_if(CombatPlaytest::enabled),
                    build_3d_map_system,
                    move_player,
                    spawn_enemies,
                    spawn_boss,
                    cinematic::on_spawn,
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
                    (travel_through_portal.after(restrict_movement).after(enemy_killed), restrict_movement)
                        .run_if(cinematic::playing),
                )
                    .after(InGameSet::Normal)
                    .before(InGameSet::Post)
                    .run_if(in_state(GameState::InGame)),
            );
    }
}

pub(crate) fn keymap_generate(
    players: Query<(), With<Player>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut writer: MessageWriter<TriggerNextFloorMessage>,
) {
    if !players.is_empty() && keys.just_pressed(KeyCode::ControlLeft) {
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
    } else if let Ok(mut combat) = players.single_mut() {
        for (key, power) in [
            (KeyCode::F6, RunUpgrade::FlipFinisher),
            (KeyCode::F6, RunUpgrade::SmokeForm),
            (KeyCode::Digit1, RunUpgrade::Backblast),
            (KeyCode::Digit2, RunUpgrade::SplitBell),
            (KeyCode::Digit3, RunUpgrade::BellChoir),
        ] {
            if keys.just_pressed(key) {
                combat.grant(power);
            }
        }
    }
}

fn reset_playtest_player(
    panel: Res<powers::PowerPanel>,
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
    commands.entity(player).insert(panel.build()).insert(CriticalHit {
        chance: 0.0,
        multiplier: manifest.player_data.crit_multiplier,
    });
    commands.run_system_cached_with(give, (player, panel.items()));
}

fn give(
    In((player, found)): In<(Entity, Vec<Item>)>,
    mut players: Query<(&mut Items, &mut Health, &mut Damage, &mut Revenge)>,
) {
    if let Ok((mut items, mut health, mut damage, mut rage)) = players.get_mut(player) {
        for item in found {
            items.take(item, &mut health, &mut damage, &mut rage);
        }
    }
}

pub(crate) fn generate_floor(
    mut requests: MessageReader<TriggerNextFloorMessage>,
    mut writer: MessageWriter<GenerateFloorMessage>,
    mut floor: ResMut<FloorResource>,
    mut map: ResMut<MapResource>,
    mut portal: ResMut<PortalProgress>,
    domain_manifest: Res<DomainManifest>,
    playtest: Res<CombatPlaytest>,
    lab: Option<Res<crate::playground::Playground>>,
    pickups: Query<Entity, With<Pickup>>,
    effects: Query<Entity, bevy::prelude::Or<(With<EyeBolt>, With<crate::attack::RelicBurst>, With<crate::attack::Phantom>, With<crate::player::evolve::Storm>)>>,
    mut commands: Commands,
) {
    if requests.is_empty() {
        return;
    }
    requests.clear();
    // New runs and the combat sandbox have no previous exit to unlock.
    if floor.floor > 0 && !playtest.0 && !portal.is_open() {
        return;
    }

    let next_floor = if playtest.0 { lab.as_ref().map_or(1, |lab| lab.depth) } else { floor.floor + 1 };
    let Some(domain) = domain_manifest
        .domains
        .values()
        .find(|domain| (domain.floors.0..=domain.floors.1).contains(&next_floor))
    else {
        warn!("No domain configured for floor {next_floor}; keeping the current floor");
        return;
    };

    let arena = playtest.0 && lab.as_ref().is_none_or(|lab| !lab.full_floor());
    let is_boss_floor = !arena && domain.floors.1 == next_floor;
    let (blueprint, seed) = if arena || is_boss_floor {
        (
            Map {
                rooms: vec![Room::new(IVec2::new(8, 8), 5)],
                bridges: Vec::new(),
            },
            1,
        )
    } else {
        let seed = lab.as_ref().map_or_else(|| Rng::new().u64(..), |lab| lab.seed);
        (generate_map(&domain_manifest.floor_plan(domain, next_floor), seed), seed)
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
    portal.set_theme(&domain_manifest, next_floor);
    portal.boss_locked = is_boss_floor;
    let boss = floor.boss.take();
    for entity in floor.enemies.drain(..).chain(boss) {
        commands.entity(entity).try_despawn();
    }
    for entity in pickups.iter().chain(effects.iter()) {
        commands.entity(entity).try_despawn();
    }
    floor.relic_offer.clear();
    floor.drops.clear();
    if !playtest.0 && RELIC_FLOORS.contains(&next_floor) {
        floor.pending_relics += 1;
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
            ChargePhase,
            AttackPhase,
            RecoverPhase,
            DashStrike,
            HookReady,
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
    assets: Res<AssetServer>,
    mut floor: ResMut<FloorResource>,
    mut portal: ResMut<PortalProgress>,
    mut events: MessageReader<SpawnFloorEntitiesMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    mut players: Query<&mut Health, With<Player>>,
) {
    let (Some(event), Some(domain)) = (events.read().last(), floor.domain.as_ref()) else {
        return;
    };
    if !portal.boss_locked {
        return;
    }
    for mut health in &mut players {
        let rest = (health.max as f32 * BOSS_REST).round() as u32;
        health.heal(rest);
    }
    if let Some(data) = boss_manifest.get_by_name(domain.boss.clone()) {
        let kind = if floor.floor == 5 {
            floor.opening_boss
        } else {
            BossKind::DemonSlime
        };
        floor.boss = Some(spawn_slime(
            &assets,
            &mut commands,
            &mut meshes,
            &mut materials,
            data,
            domain,
            kind,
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
    bosses: Query<(&Health, &XP, &BossKind), With<Boss>>,
    mut players: Query<(&mut Health, &mut PlayerCombat, &mut XP), (With<Player>, Without<Boss>)>,
    bolts: Query<Entity, With<EyeBolt>>,
    mut defeated: MessageWriter<BossDefeated>,
    mut commands: Commands,
) {
    let Some(boss) = floor.boss else { return };
    let Ok((health, reward, &kind)) = bosses.get(boss) else {
        return;
    };
    if health.current > 0 {
        return;
    }
    let Ok((mut player_health, mut combat, mut xp)) = players.single_mut() else {
        return;
    };
    if player_health.current == 0 {
        return;
    }

    let unlocked = !combat.has(kind.power());
    combat.grant(kind.power());
    if !unlocked {
        // He already has this power, so another one waits at the portal.
        floor.pending_relics += 1;
    }
    let missing = player_health.max;
    player_health.heal(missing);
    xp.amount = xp.amount.saturating_add(reward.amount);
    floor.boss = None;
    portal.boss_locked = false;
    for entity in bolts.iter().chain(std::iter::once(boss)) {
        commands.entity(entity).try_despawn();
    }
    defeated.write(BossDefeated { kind, unlocked });
}

fn spawn_enemies(
    mut commands: Commands,
    manifest: Res<EnemyManifest>,
    domains: Res<DomainManifest>,
    mut floor: ResMut<FloorResource>,
    mut events: MessageReader<SpawnFloorEntitiesMessage>,
    assets: Res<AssetServer>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    playtest: Res<CombatPlaytest>,
    lab: Option<Res<crate::playground::Playground>>,
    map: Res<MapResource>,
    finds: Query<&Items, With<Player>>,
) {
    let (Some(event), Some(domain)) = (events.read().last(), floor.domain.as_ref()) else {
        return;
    };
    let arena = playtest.0 && lab.as_ref().is_none_or(|lab| !lab.full_floor());
    if !arena && domain.floors.1 == floor.floor {
        return;
    }

    let depth = floor.floor;
    let Some(mut mix) = domains.spawn_mix(depth) else {
        warn!("No enemy region configured for floor {depth}");
        return;
    };
    let palette = mix.current.palette;
    if arena {
        let pack = [
            ("Maw Crawler", Vec2::new(0.0, -30.0), 135),
            ("Sporeling", Vec2::new(-32.0, 0.0), 75),
            ("Flying Eye", Vec2::new(-20.0, 20.0), 85),
        ];
        let solo;
        let targets = match lab.as_deref().map(|lab| lab.subject()) {
            Some(crate::playground::Subject::Empty) => &[][..],
            Some(crate::playground::Subject::Solo(name)) => {
                solo = [(name, Vec2::new(0., -30.), 135)];
                &solo[..]
            }
            _ => &pack[..],
        };
        for &(name, offset, health) in targets {
            if let (Some(kind), Some(data)) =
                (EnemyKind::from_name(name), manifest.get_by_name(name))
            {
                let entity = kind.load(&assets, &mut materials, palette, false).spawn(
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

    let load_roster = |region: &EnemyRegion, materials: &mut Assets<ToonMaterial>| {
        region
            .enemies
            .iter()
            .filter_map(|(weight, name)| {
                let kind = EnemyKind::from_name(name)?;
                if *weight == 0 || (matches!(kind, EnemyKind::Gargoyle) && depth < 3) {
                    return None;
                }
                let data = manifest.get_by_name(name.as_str())?;
                Some((
                    *weight,
                    data,
                    kind.load(&assets, materials, region.palette, false).for_region(region),
                ))
            })
            .collect::<Vec<_>>()
    };
    let roster = load_roster(mix.current, &mut materials);
    if roster.is_empty() {
        warn!("No valid enemies configured for floor {depth}");
        return;
    }
    let mut visitors = std::collections::HashMap::new();

    let rand = Rng::with_seed(event.seed);
    let plan = domains.floor_plan(domain, depth);
    let mut rooms = event.spawn_rooms.clone();
    let sporeling = roster.iter().find(|(_, data, _)| data.name == "Sporeling");
    let after_boss = floor.floor > 1 && floor.floor == domain.floors.0;
    // Tile collection iterates a hash map. Canonicalize before seeded selection.
    for room in &mut rooms {
        room.sort_unstable_by_key(|pos| (pos.x as i32, pos.y as i32));
    }
    let mut opening_pack = Vec::new();
    if let Some(entrance) = rooms.first_mut() {
        if after_boss && sporeling.is_some() {
            opening_pack = dash_pack(entrance, event.player_pos, &map);
        }
        // Keep the spawn area quiet. The post-boss pack takes the entrance slots.
        entrance.retain(|pos| pos.distance_squared(event.player_pos) >= 38.0_f32.powi(2));
        entrance.sort_unstable_by(|a, b| {
            b.distance_squared(event.player_pos)
                .total_cmp(&a.distance_squared(event.player_pos))
        });
        entrance.truncate(usize::from(opening_pack.is_empty()));
    }
    for room in rooms.iter_mut().skip(1) {
        rand.shuffle(room);
        room.truncate(room_budget(room.len(), plan.enemies_per_room, &rand));
    }
    let count = rooms.iter().map(Vec::len).sum();
    let mut remaining = spread_spawns(rooms, count);
    // Replace a distant regular spawn. Never take a slot from the dash tutorial.
    let crown = finds.iter().any(|items| items.has(Item::CrackedCrown));
    let elite = scheduled_elite(&domain.elites, floor.floor, crown);
    let mut elite_spawn = None;
    if let Some(name) = elite {
        if let (Some(kind), Some(data)) = (EnemyKind::from_name(name), manifest.get_by_name(name)) {
            if let Some((index, _)) = remaining.iter().enumerate().max_by(|(_, a), (_, b)| {
                a.distance_squared(event.player_pos)
                    .total_cmp(&b.distance_squared(event.player_pos))
            }) {
                elite_spawn = Some((
                    remaining.swap_remove(index),
                    data,
                    kind.load(&assets, &mut materials, palette, true).for_region(mix.current),
                ));
            }
        } else {
            warn!("Unknown elite enemy {name}");
        }
    }
    // The guaranteed dash tutorial and scheduled elite always use the local look.
    if let Some((_, data, model)) = sporeling {
        for position in opening_pack {
            floor
                .enemies
                .push(model.spawn(&mut commands, data, position, event.player_pos));
        }
    }

    let mut guaranteed_locals = roster.iter();
    for position in remaining {
        let region = mix.pick(rand.u8(0..100));
        let visitor = if region.start != mix.current.start {
            // Load each visiting roster only on the first successful roll.
            let pool = visitors
                .entry(region.start)
                .or_insert_with(|| load_roster(region, &mut materials));
            weighted_enemy(pool, &rand)
        } else {
            None
        };
        let entry = visitor
            .or_else(|| guaranteed_locals.next())
            .or_else(|| weighted_enemy(&roster, &rand));
        if let Some((_, data, model)) = entry {
            floor
                .enemies
                .push(model.spawn(&mut commands, data, position, event.player_pos));
        }
    }
    if let Some((position, data, model)) = elite_spawn {
        let entity = model.spawn(&mut commands, data, position, event.player_pos);
        floor.enemies.push(entity);
    }
}

/// With the Cracked Crown every floor has one: the next one of this region, or its last.
fn scheduled_elite(elites: &[(u32, String)], depth: u32, always: bool) -> Option<&str> {
    elites
        .iter()
        .find(|(floor, _)| if always { *floor >= depth } else { *floor == depth })
        .or_else(|| elites.last().filter(|_| always))
        .map(|(_, name)| name.as_str())
}

fn weighted_enemy<'a, T, U>(pool: &'a [(u32, T, U)], rand: &Rng) -> Option<&'a (u32, T, U)> {
    let total = pool.iter().map(|entry| entry.0).sum::<u32>();
    if total == 0 {
        return None;
    }
    let mut roll = rand.u32(0..total);
    pool.iter().find(|(weight, _, _)| {
        if roll < *weight {
            return true;
        }
        roll -= *weight;
        false
    })
}

fn dash_pack(entrance: &[Vec2], from: Vec2, map: &MapResource) -> Vec<Vec2> {
    let mut opening_pack = Vec::new();
    for direction in 0..8 {
        let heading = Vec2::from_angle(direction as f32 * std::f32::consts::FRAC_PI_4);
        let pack: Vec<_> = entrance
            .iter()
            .copied()
            .filter(|&position| {
                let offset = position - from;
                offset.dot(heading) >= 19.0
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
    opening_pack
}

fn room_budget(slots: usize, target: f32, rng: &Rng) -> usize {
    let count = target.floor() as usize + usize::from(rng.f32() < target.fract());
    // Leave at least two free spawn positions per enemy in small rooms.
    count.min(slots / 3)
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

pub(crate) fn enemy_killed(
    mut event: MessageReader<EnemyKilledMessage>,
    mut level: ResMut<FloorResource>,
    mut commands: Commands,
) {
    for killed in event.read() {
        level.enemies.retain(|e| *e != killed.0);

        commands.entity(killed.0).try_despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crown_puts_an_elite_on_every_floor() {
        let elites = [(9, "Echo".into()), (14, "Cinder".into())];
        let who = |depth, crown| scheduled_elite(&elites, depth, crown);
        assert_eq!([6, 9, 14, 17].map(|depth| who(depth, false)), [None, Some("Echo"), Some("Cinder"), None]);
        assert_eq!([6, 9, 11, 17].map(|depth| who(depth, true)), [Some("Echo"), Some("Echo"), Some("Cinder"), Some("Cinder")]);
    }

    #[test]
    fn seal_waits_for_the_last_enemy_then_opens_before_charging() {
        use crate::rendering::cinematic::BeginDescent;
        use bevy::prelude::*;
        use std::time::Duration;

        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(100));
        let first = app.world_mut().spawn_empty().id();
        let last = app.world_mut().spawn_empty().id();
        app.world_mut().spawn((Player, Transform::default(), Health::new(100)));
        app.insert_resource(time)
            .insert_resource(FloorResource {
                floor: 1,
                enemies: vec![first, last],
                ..default()
            })
            .insert_resource(PortalProgress::new(Some(Vec2::ZERO)))
            .add_message::<EnemyKilledMessage>()
            .add_message::<BeginDescent>()
            .add_systems(Update, (enemy_killed, travel_through_portal).chain());

        app.world_mut().write_message(EnemyKilledMessage(first));
        for _ in 0..25 {
            app.update();
            let portal = app.world().resource::<PortalProgress>();
            assert_eq!(portal.opening(), 0.0);
            assert_eq!(portal.fraction(), 0.0);
        }
        app.world_mut().write_message(EnemyKilledMessage(last));
        app.update();
        let portal = app.world().resource::<PortalProgress>();
        assert!(portal.opening() > 0.0 && !portal.is_open());
        for _ in 0..6 {
            app.update();
        }
        let portal = app.world().resource::<PortalProgress>();
        assert!(portal.is_open());
        assert_eq!(portal.fraction(), 0.0);
        app.update();
        assert!(app.world().resource::<PortalProgress>().fraction() > 0.0);
    }

    #[test]
    fn defeating_boss_grants_power_and_opens_exit_once() {
        for kind in [BossKind::DemonSlime, BossKind::BellKeeper] {
            check_boss_reward(kind);
        }
    }

    fn check_boss_reward(kind: BossKind) {
        use bevy::prelude::*;
        let mut app = App::new();
        let boss = app
            .world_mut()
            .spawn((Boss, kind, Health::new(1), XP::new(1500)))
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
            .has(kind.power()));

        app.world_mut().get_mut::<Health>(boss).unwrap().current = 0;
        app.update();
        app.update();

        assert!(!app.world().resource::<PortalProgress>().boss_locked);
        assert!(app
            .world()
            .get::<PlayerCombat>(player)
            .unwrap()
            .has(kind.power()));
        assert_eq!(
            app.world()
                .get::<PlayerCombat>(player)
                .unwrap()
                .has_damaging_dash(),
            kind == BossKind::DemonSlime
        );
        assert_eq!(app.world().get::<XP>(player).unwrap().amount, 1500);
        assert!(app.world().get::<Boss>(boss).is_none());
        let messages = app.world().resource::<Messages<BossDefeated>>();
        assert_eq!(messages.get_cursor().read(messages).count(), 1);
    }

    #[test]
    fn combat_rooms_respect_capacity_and_the_dash_pack_has_a_clear_lane() {
        let rng = Rng::with_seed(1);
        assert_eq!(room_budget(10, 7.0, &rng), 3);
        assert_eq!(room_budget(70, 7.0, &rng), 7);
        let manifest = crate::manifest::floor::shipped_manifest();
        let domain = manifest.domains.values().find(|d| d.floors.0 == 6).unwrap();
        let plan = manifest.floor_plan(domain, 6);
        for seed in 0..128 {
            let map = MapResource::new(generate_map(&plan, seed));
            let entrance = &map.blueprint.rooms[0];
            let from = entrance.pos.as_vec2() * crate::map::generation::TILE_SIZE;
            let positions: Vec<_> = map.tiles.values()
                .filter(|t| t.first_room && t.spawnable)
                .map(|t| map.tile_to_world_2d(t))
                .collect();
            let pack = dash_pack(&positions, from, &map);
            assert_eq!(pack.len(), 2, "seed {seed}");
            assert_eq!((pack[0] - from).perp_dot(pack[1] - from), 0.0);
        }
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

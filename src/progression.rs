pub(crate) mod menu;
use bevy::prelude::*;
use bevy_persistent::prelude::*;
use serde::{Deserialize, Serialize};
use turborand::{rng::Rng, TurboRand};

use crate::{
    boss::{Boss, BossKind},
    controller::{attack_ability, dash_ability},
    enemy::Enemy,
    floor::{BossDefeated, CombatPlaytest, FloorResource, TriggerNextFloorMessage},
    game_states::ingame::InGameSet,
    manifest::player::PlayerManifest,
    map::walkable::PortalProgress,
    movement::easing::EaseTo,
    player::{
        combat::{PlayerCombat, RunUpgrade},
        spawn_player_entity, Player,
    },
    state::State,
    stats::{Cooldown, Damage, Health, Money},
    GameState,
};

#[derive(Component, Default, Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub(crate) enum Footwork {
    #[default]
    Standard,
    Sidestep,
    LongStride,
}

impl Footwork {
    pub fn distance(self) -> f32 {
        match self {
            Self::Standard => 1.,
            Self::Sidestep => 0.75,
            Self::LongStride => 1.30,
        }
    }

    fn recharge(self) -> f32 {
        match self {
            Self::Standard => 1.,
            Self::Sidestep => 0.8,
            Self::LongStride => 1.15,
        }
    }
}

// Separate from the legacy bincode statistics so new fields can default on load.
#[derive(Resource, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Profile {
    pub coins: u32,
    blades: u8,
    hide: u8,
    pub combat_dashes: u32,
    pub style: Footwork,
    pub slime_kills: u32,
    pub keeper_kills: u32,
}

pub(crate) type Save = Persistent<Profile>;

const MILESTONE: u32 = 50;
pub(crate) const RELICS: [(RunUpgrade, &str); 10] = [
    (RunUpgrade::Backblast, "Backblast   burst where you start a dash"),
    (RunUpgrade::SplitBell, "Split Bell   dagger kills explode"),
    (RunUpgrade::LooseSpring, "Loose Spring   second dash charge"),
    (RunUpgrade::EchoingSteel, "Echoing Steel   third cut repeats at 50%"),
    (RunUpgrade::HeavyLanding, "Heavy Landing   flip pulls enemies in"),
    (RunUpgrade::Cleave, "Cleave   wider third swing"),
    (RunUpgrade::Ambush, "Ambush   double first hit after dash"),
    (RunUpgrade::LongBlades, "Long Blades   +40% reach"),
    (RunUpgrade::QuickHands, "Quick Hands   faster swings"),
    (
        RunUpgrade::BloodPrice,
        "Blood Price   +40% DMG below half HP",
    ),
];

impl Profile {
    pub const RANKS: u8 = 10;
    /// Percent of the starting value, per rank.
    const BLADES: u8 = 4;
    const HIDE: u8 = 5;

    fn price(rank: u8) -> Option<u32> {
        const PRICES: [u32; Profile::RANKS as usize] =
            [100, 140, 200, 270, 380, 540, 750, 1050, 1480, 2070];
        PRICES.get(rank as usize).copied()
    }

    fn buy(&mut self, blades: bool) {
        let rank = if blades {
            &mut self.blades
        } else {
            &mut self.hide
        };
        if let Some(price) = Self::price(*rank).filter(|cost| *cost <= self.coins) {
            self.coins -= price;
            *rank += 1;
        }
    }

    fn cycle(&mut self) {
        if self.combat_dashes >= MILESTONE {
            self.style = match self.style {
                Footwork::Standard => Footwork::Sidestep,
                Footwork::Sidestep => Footwork::LongStride,
                Footwork::LongStride => Footwork::Standard,
            };
        }
    }

    pub fn apply(&self, commands: &mut Commands, player: Entity, manifest: &PlayerManifest) {
        let base = &manifest.player_data;
        let bonus =
            |value: u32, percent: u8| (value as f32 * (1.0 + percent as f32 / 100.)).round() as u32;
        commands.entity(player).insert((
            Health::new(bonus(base.health, self.hide.min(Self::RANKS) * Self::HIDE)),
            Damage::new(bonus(base.damage, self.blades.min(Self::RANKS) * Self::BLADES)),
            Money(self.coins),
            self.style,
            Cooldown::new((base.cooldown as f32 * self.style.recharge()).round() as u32),
        ));
    }

    fn opening_boss(&self, alternate: bool) -> BossKind {
        if self.slime_kills > 0 && alternate {
            BossKind::BellKeeper
        } else {
            BossKind::DemonSlime
        }
    }
}

pub(crate) fn setup(commands: &mut Commands, dir: &std::path::Path) {
    let save = Save::builder()
        .name("progression")
        .format(StorageFormat::JsonPretty)
        .path(dir.join("progression.json"))
        .default(Profile::default())
        .build()
        .expect("Failed to load progression");
    commands.insert_resource(save);
}

pub(crate) fn register(app: &mut App) {
    menu::register(app);
    app.add_systems(
        Update,
        crate::boss::chain_hook
            .run_if(in_state(GameState::InGame))
            .run_if(crate::rendering::cinematic::playing)
            .after(attack_ability)
            .before(InGameSet::Post),
    );
    app.add_systems(
        Update,
        (
            between_runs
                .before(crate::floor::generate_floor)
                .after(crate::floor::keymap_generate),
            record_dash
                .after(dash_ability)
                .before(crate::movement::easing::ease_to_position),

            bank.after(crate::pickup::collect_pickups)
                .before(InGameSet::Post),
            record_boss.after(crate::floor::resolve_boss_defeat),
            choose_relic
                .run_if(crate::rendering::cinematic::playing)
                .after(crate::rendering::cinematic::on_spawn)
                .before(InGameSet::Normal),
        )
            .run_if(in_state(GameState::InGame))
            .run_if(CombatPlaytest::disabled),
    )
    .add_systems(
        Last,
        save_changes
            .run_if(in_state(GameState::InGame))
            .run_if(CombatPlaytest::disabled),
    );
}

fn save_changes(save: Res<Save>) {
    if save.is_changed() {
        if let Err(error) = save.persist() {
            error!("Could not save progression: {error}");
        }
    }
}

fn bank(players: Query<&Money, (With<Player>, Changed<Money>)>, mut save: ResMut<Save>) {
    if let Ok(wallet) = players.single() {
        if wallet.0 != save.coins {
            save.coins = wallet.0;
        }
    }
}

fn record_dash(
    player: Query<(&State, &Transform), (With<Player>, Added<EaseTo>)>,
    enemies: Query<(&Health, &Transform, Has<Boss>), Or<(With<Enemy>, With<Boss>)>>,
    mut save: ResMut<Save>,
) {
    let Ok((State::Dashing, pose)) = player.single() else {
        return;
    };
    if enemies.iter().any(|(hp, enemy, boss)| {
        let range = if boss {
            crate::boss::NOTICE_DISTANCE
        } else {
            crate::enemy::NOTICE_DISTANCE
        };
        hp.current > 0
            && enemy
                .translation
                .xy()
                .distance_squared(pose.translation.xy())
                <= range * range
    }) {
        save.combat_dashes = save.combat_dashes.saturating_add(1);
    }
}

fn record_boss(mut events: MessageReader<BossDefeated>, mut save: ResMut<Save>) {
    for event in events.read() {
        let kills = match event.kind {
            BossKind::DemonSlime => &mut save.slime_kills,
            BossKind::BellKeeper => &mut save.keeper_kills,
        };
        *kills = kills.saturating_add(1);
    }
}

pub(crate) fn won(floor: &FloorResource, portal: &PortalProgress) -> bool {
    floor.floor > 0
        && portal.destination.is_none()
        && !portal.boss_locked
        && floor.boss.is_none()
        && floor
            .domain
            .as_ref()
            .is_some_and(|domain| domain.floors.1 == floor.floor)
}

fn between_runs(
    menu: Option<Res<menu::Menu>>,
    keys: Res<ButtonInput<KeyCode>>,
    players: Query<Entity, With<Player>>,
    mut save: ResMut<Save>,
    mut floor: ResMut<FloorResource>,
    mut portal: ResMut<PortalProgress>,
    mut requests: MessageWriter<TriggerNextFloorMessage>,
    assets: Res<AssetServer>,
    manifest: Res<PlayerManifest>,
    mut commands: Commands,
) {
    if floor.floor == 0 {
        floor.opening_boss = save.opening_boss(Rng::new().bool());
        return;
    }
    if !players.is_empty() && !won(&floor, &portal) {
        return;
    }
    let clicked = menu.as_ref().and_then(|m| m.clicked);
    if keys.just_pressed(KeyCode::Digit1) || clicked == Some(menu::Action::Blades) {
        save.buy(true);
    }
    if keys.just_pressed(KeyCode::Digit2) || clicked == Some(menu::Action::Health) {
        save.buy(false);
    }
    if keys.just_pressed(KeyCode::Digit3) || clicked == Some(menu::Action::Style) {
        save.cycle();
    }
    if !keys.just_pressed(KeyCode::F5) && clicked != Some(menu::Action::Retry) {
        return;
    }
    for player in &players {
        commands.entity(player).try_despawn();
    }
    let player = spawn_player_entity(&mut commands, &assets, &manifest);
    save.apply(&mut commands, player, &manifest);
    // Keep old enemy IDs until generate_floor has cleaned up the previous attempt.
    floor.floor = 0;
    floor.opening_boss = save.opening_boss(Rng::new().bool());
    floor.pending_relics = 0;
    floor.relic_offer.clear();
    portal.boss_locked = false;
    requests.write(TriggerNextFloorMessage);
}

pub(crate) fn relic_menu(offer: &[usize], build: &PlayerCombat) -> String {
    let mut menu = String::from("Pick a relic for this run");
    for (i, &id) in offer.iter().enumerate() {
        let (power, description) = RELICS[id];
        menu.push_str(&format!("\n[{}] {}", i + 1, description));
        if (power == RunUpgrade::Backblast && build.has(RunUpgrade::SplitBell))
            || (power == RunUpgrade::SplitBell && build.has(RunUpgrade::Backblast))
        {
            menu.push_str("\n    + Bell Choir   burst kills explode too");
        }
    }
    menu
}

pub(crate) fn relics(build: &PlayerCombat) -> String {
    RELICS
        .iter()
        .filter(|(power, _)| build.has(*power))
        .map(|(_, name)| format!("\n{name}"))
        .chain(build.bell_choir().then(|| "\nBell Choir   burst kills explode too".to_owned()))
        .collect()
}

fn choose_relic(
    keys: Res<ButtonInput<KeyCode>>,
    mut players: Query<&mut PlayerCombat, With<Player>>,
    mut floor: ResMut<FloorResource>,
) {
    if floor.pending_relics == 0 {
        return;
    }
    let Ok(mut build) = players.single_mut() else {
        return;
    };
    if floor.relic_offer.is_empty() {
        roll_offer(&mut floor, &build);
        return;
    }
    let keys_by_slot = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3];
    if let Some(slot) = keys_by_slot.iter().position(|&key| keys.just_pressed(key)) {
        if let Some(&id) = floor.relic_offer.get(slot) {
            build.grant(RELICS[id].0);
            floor.pending_relics -= 1;
            floor.relic_offer.clear();
            if floor.pending_relics > 0 {
                roll_offer(&mut floor, &build);
            }
        }
    }
}

fn roll_offer(floor: &mut FloorResource, build: &PlayerCombat) {
    floor.relic_offer = (0..RELICS.len())
        .filter(|&id| !build.has(RELICS[id].0))
        .filter(|&id| RELICS[id].0 != RunUpgrade::HeavyLanding || build.has_finisher())
        .collect();
    Rng::new().shuffle(&mut floor.relic_offer);
    floor.relic_offer.truncate(3);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movement::easing::EaseFunction;

    #[test]
    fn purchases_stop_at_funds_and_rank_limits() {
        let mut profile = Profile {
            coins: 100,
            ..default()
        };
        profile.buy(true);
        profile.buy(false);
        assert_eq!((profile.coins, profile.blades, profile.hide), (0, 1, 0));
        profile.coins = 7000;
        for _ in 0..12 {
            profile.buy(false);
        }
        assert_eq!((profile.coins, profile.hide), (20, 10));
    }

    #[test]
    fn only_a_slime_win_opens_the_rotation() {
        let mut profile = Profile::default();
        assert_eq!(profile.opening_boss(true), BossKind::DemonSlime);
        profile.slime_kills = 1;
        assert_eq!(profile.opening_boss(false), BossKind::DemonSlime);
        assert_eq!(profile.opening_boss(true), BossKind::BellKeeper);
    }

    #[test]
    fn combat_dashes_count_once_and_profile_round_trips() {
        let dir = std::env::temp_dir().join(format!("rr-profile-{}", Rng::new().u64(..)));
        let mut app = App::new();
        setup(&mut app.world_mut().commands(), &dir);
        app.world_mut().flush();
        app.add_systems(Update, (record_dash, bank))
            .add_systems(Last, save_changes);
        let dash = || EaseTo::new(Vec2::X, EaseFunction::Dash, 0.5);
        let player = app
            .world_mut()
            .spawn((
                Player,
                Transform::default(),
                Money(200),
                State::Dashing,
                dash(),
            ))
            .id();
        app.update();
        assert_eq!(app.world().resource::<Save>().combat_dashes, 0);
        app.world_mut()
            .spawn((Enemy, Health::new(1), Transform::default()));
        app.world_mut().entity_mut(player).remove::<EaseTo>();
        app.update();
        app.world_mut().entity_mut(player).insert(dash());
        app.update();
        app.update();
        let mut profile = app.world_mut().resource_mut::<Save>();
        assert_eq!(profile.combat_dashes, 1);
        profile.cycle();
        assert_eq!(profile.style, Footwork::Standard);
        profile.combat_dashes = MILESTONE;
        profile.cycle();
        profile.buy(true);
        app.update();
        let mut reload = App::new();
        setup(&mut reload.world_mut().commands(), &dir);
        reload.world_mut().flush();
        let profile = reload.world().resource::<Save>();
        assert_eq!(
            (profile.coins, profile.blades, profile.combat_dashes),
            (100, 1, 50)
        );
        assert_eq!(profile.style, Footwork::Sidestep);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn retry_after_death_restores_purchases_and_unlocks_the_old_arena() {
        use crate::{animation::DirectionalAnimations, manifest::player::PlayerData};
        let dir = std::env::temp_dir().join(format!("rr-retry-{}", Rng::new().u64(..)));
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<bevy::gltf::Gltf>()
            .init_asset::<WorldAsset>()
            .add_message::<TriggerNextFloorMessage>()
            .insert_resource(PlayerManifest {
                player_data: PlayerData {
                    health: 250,
                    damage: 30,
                    speed: 36,
                    cooldown: 650,
                    size: Vec2::ONE,
                    hitbox: Vec2::ONE,
                    xp: 0,
                    growth: crate::manifest::player::Growth {
                        xp_curve: 80,
                        level_health: 15,
                        level_damage: 1.8,
                        level_speed: 1,
                        level_heal: 0.35,
                    },
                    crit_chance: 0.15,
                    crit_multiplier: 1.75,
                    feet_offset: None,
                    texture: default(),
                    atlas: default(),
                    animations: DirectionalAnimations(default()),
                },
            })
            .insert_resource(FloorResource {
                floor: 5,
                pending_relics: 1,
                relic_offer: vec![1, 2, 3],
                ..default()
            })
            .init_resource::<PortalProgress>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, between_runs);
        setup(&mut app.world_mut().commands(), &dir);
        app.world_mut().flush();
        app.world_mut().resource_mut::<PortalProgress>().boss_locked = true;
        let mut save = app.world_mut().resource_mut::<Save>();
        save.coins = 240;
        save.combat_dashes = 50;
        save.cycle();
        save.buy(true);
        save.buy(false);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::F5);
        app.update();
        let world = app.world_mut();
        let (hp, damage, coins, cooldown, build) = world
            .query_filtered::<(&Health, &Damage, &Money, &Cooldown, &PlayerCombat), With<Player>>()
            .single(world)
            .unwrap();
        assert_eq!(
            (hp.current, hp.max, damage.amount, coins.0),
            (263, 263, 31, 40)
        );
        assert!((cooldown.timer.duration().as_secs_f32() - 0.52).abs() < 0.001);
        assert!(relics(build).is_empty());
        assert!(!world.resource::<PortalProgress>().boss_locked);
        assert_eq!(world.resource::<FloorResource>().pending_relics, 0);
        assert!(world.resource::<FloorResource>().relic_offer.is_empty());
        assert_eq!(
            world.resource::<Messages<TriggerNextFloorMessage>>().len(),
            1
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_relic_is_granted_once_and_a_fresh_player_has_no_run_powers() {
        let mut app = App::new();
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::Digit1);
        app.insert_resource(keys)
            .insert_resource(FloorResource {
                pending_relics: 2,
                ..default()
            })
            .add_systems(Update, choose_relic);
        let player = app
            .world_mut()
            .spawn((Player, PlayerCombat::default()))
            .id();
        app.update();
        let offer = &app.world().resource::<FloorResource>().relic_offer;
        assert_eq!(offer.len(), 3);
        let picked = offer[0];
        app.update();
        let floor = app.world().resource::<FloorResource>();
        assert_eq!(floor.pending_relics, 1);
        assert_eq!(floor.relic_offer.len(), 3);
        assert!(!floor.relic_offer.contains(&picked));
        let mut build = app.world_mut().get_mut::<PlayerCombat>(player).unwrap();
        assert!(build.has(RELICS[picked].0));
        build.grant(RunUpgrade::ChainHook);
        app.world_mut().entity_mut(player).despawn();
        let fresh = app
            .world_mut()
            .spawn((Player, PlayerCombat::default()))
            .id();
        let build = app.world().get::<PlayerCombat>(fresh).unwrap();
        assert!(!build.has(RELICS[picked].0));
        assert!(!build.has(RunUpgrade::ChainHook));
    }
}

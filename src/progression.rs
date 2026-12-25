pub(crate) mod menu;
pub(crate) mod pick;
use std::cmp::Ordering;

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
        items::Items,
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

/// Where a click cuts. J always cuts the way he walks.
#[derive(Default, Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub(crate) enum Aim {
    #[default]
    Mouse,
    Movement,
}

// Separate from the legacy bincode statistics so new fields can default on load.
#[derive(Resource, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Profile {
    pub coins: u32,
    blades: u8,
    hide: u8,
    pub combat_dashes: u32,
    /// Every level he gained, over all runs.
    pub levels: u32,
    pub style: Footwork,
    pub slime_kills: u32,
    pub keeper_kills: u32,
    pub aim: Aim,
}

pub(crate) type Save = Persistent<Profile>;

const MILESTONE: u32 = 50;
/// After this many levels a new level also heals him.
const HEALING_LEVELS: u32 = 20;

/// If a new level heals him.
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub(crate) enum LevelHealing {
    #[default]
    Locked,
    /// This is the level that unlocked it.
    New,
    Known,
}

/// The powers he can take at a portal. The others come from bosses and levels.
pub(crate) const RELICS: [RunUpgrade; 11] = [
    RunUpgrade::Backblast,
    RunUpgrade::SplitBell,
    RunUpgrade::LooseSpring,
    RunUpgrade::EchoingSteel,
    RunUpgrade::HeavyLanding,
    RunUpgrade::Cleave,
    RunUpgrade::Ambush,
    RunUpgrade::LongBlades,
    RunUpgrade::QuickHands,
    RunUpgrade::BloodPrice,
    RunUpgrade::LiveSmoke,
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

    /// Counts a level.
    pub fn gain_level(&mut self) -> LevelHealing {
        self.levels = self.levels.saturating_add(1);
        match self.levels.cmp(&HEALING_LEVELS) {
            Ordering::Less => LevelHealing::Locked,
            Ordering::Equal => LevelHealing::New,
            Ordering::Greater => LevelHealing::Known,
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
            pick::offer_powers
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
    floor.drops.clear();
    portal.boss_locked = false;
    requests.write(TriggerNextFloorMessage);
}

/// What he found in this run, in words.
pub(crate) fn found(build: &PlayerCombat, items: &Items) -> String {
    RELICS
        .into_iter()
        .chain(RunUpgrade::EVOLUTIONS)
        .filter(|&power| build.shown().any(|shown| shown == power))
        .map(RunUpgrade::words)
        .chain(items.held().iter().map(|item| item.words()))
        .map(|(name, line)| format!("\n{name}: {line}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movement::easing::Easing;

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
    fn healing_on_a_level_is_earned_once() {
        let mut profile = Profile {
            levels: HEALING_LEVELS - 2,
            ..default()
        };
        assert_eq!(profile.gain_level(), LevelHealing::Locked);
        assert_eq!(profile.gain_level(), LevelHealing::New);
        assert_eq!(profile.gain_level(), LevelHealing::Known);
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
        let dash = || EaseTo::new(Vec2::X, Easing::Dash, 0.5);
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
    fn an_old_save_keeps_everything_and_aims_with_the_mouse() {
        let dir = std::env::temp_dir().join(format!("rr-old-save-{}", Rng::new().u64(..)));
        std::fs::create_dir_all(&dir).unwrap();
        let old = r#"{"coins": 90, "blades": 2, "hide": 1, "combat_dashes": 60,
            "style": "Sidestep", "slime_kills": 3, "keeper_kills": 1}"#;
        std::fs::write(dir.join("progression.json"), old).unwrap();
        let load = || {
            let mut app = App::new();
            setup(&mut app.world_mut().commands(), &dir);
            app.world_mut().flush();
            app.add_systems(Last, save_changes);
            app
        };
        let mut app = load();
        let mut save = app.world_mut().resource_mut::<Save>();
        assert_eq!((save.coins, save.blades, save.hide), (90, 2, 1));
        assert_eq!((save.style, save.slime_kills), (Footwork::Sidestep, 3));
        assert_eq!(save.aim, Aim::Mouse);
        save.aim = Aim::Movement;
        app.update();
        let app = load();
        let save = app.world().resource::<Save>();
        assert_eq!((save.aim, save.coins), (Aim::Movement, 90));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn retry_after_death_restores_purchases_and_unlocks_the_old_arena() {
        use crate::manifest::player::PlayerData;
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
                },
            })
            .insert_resource(FloorResource {
                floor: 5,
                pending_relics: 1,
                relic_offer: vec![pick::Piece::new(RunUpgrade::Cleave, Vec2::ZERO)],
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
        assert!(found(build, &Items::default()).is_empty());
        assert!(!world.resource::<PortalProgress>().boss_locked);
        assert_eq!(world.resource::<FloorResource>().pending_relics, 0);
        assert!(world.resource::<FloorResource>().relic_offer.is_empty());
        assert_eq!(
            world.resource::<Messages<TriggerNextFloorMessage>>().len(),
            1
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}

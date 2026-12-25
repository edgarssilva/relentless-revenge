use bevy::asset::AssetServer;
use bevy::ecs::message::Message;
use bevy::ecs::system::{Commands, Res};
use bevy::math::Quat;
use bevy::prelude::MouseButton;
use bevy::prelude::{Component, KeyCode, Transform, Visibility};
use bevy::reflect::Reflect;
use leafwing_input_manager::prelude::InputMap;

use crate::controller::Controlled;
use crate::layers::world_z;
use crate::manifest::player::PlayerManifest;
use crate::Progression;
use crate::{
    attack::Damageable,
    movement::direction::Direction,
    state::State,
    stats::{Cooldown, Damage, Health, MovementSpeed, StatsBundle, XP},
};

use crate::stats::{CriticalHit, Level, Money, Revenge};
use leafwing_input_manager::Actionlike;

pub(crate) mod cape;
pub(crate) mod combat;
pub(crate) mod dash;
pub(crate) mod evolve;
pub(crate) mod hood;
pub(crate) mod hud;
pub(crate) mod items;
pub(crate) mod powers;
pub(crate) mod smoke_form;
mod visual;
pub(crate) use visual::{
    spawn_flip_rings, update_player_attack_pose, update_player_visual, ChannelHand, PlayerHead,
    PlayerVisual, HeroAsset,
};

#[derive(Component)]
pub struct Player;

#[derive(Message)]
pub(crate) struct PlayerHit(pub u32);

#[derive(Message)]
pub(crate) struct PlayerLevelUp {
    pub level: i32,
    /// A new move that came with it.
    pub learned: Option<combat::RunUpgrade>,
    pub healing: crate::progression::LevelHealing,
}

pub fn spawn_player(
    mut commands: Commands,
    assets: Res<AssetServer>,
    manifest: Res<PlayerManifest>,
    save: Res<crate::progression::Save>,
) {
    let player = spawn_player_entity(&mut commands, &assets, &manifest);
    save.apply(&mut commands, player, &manifest);
}

pub(crate) fn spawn_player_entity(
    commands: &mut Commands,
    assets: &AssetServer,
    manifest: &PlayerManifest,
) -> bevy::prelude::Entity {
    let data = &manifest.player_data;

    let player = commands
        .spawn((
            Player,
            Visibility::default(),
            Transform::from_xyz(80., 80., world_z::PLAYER)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            Controlled::default(),
            Direction::South,
            State::Idle,
            StatsBundle {
                health: Health::new(data.health),
                damage: Damage::new(data.damage),
                speed: MovementSpeed::new(data.speed),
                xp: XP::new(data.xp),
                cooldown: Cooldown::new(data.cooldown),
            },
            (
                combat::PlayerCombat::default(),
                smoke_form::SmokeForm::default(),
                items::Items::default(),
                crate::enemy::ContactRecovery::default(),
                crate::controller::Combo::default(),
                Progression(data.growth),
                Level::default(),
                Money::default(),
                CriticalHit {
                    chance: data.crit_chance,
                    multiplier: data.crit_multiplier,
                },
            ),
            Revenge::default(),
            Damageable,
            default_keybindings(),
        ))
        .id();
    visual::spawn_visual(commands, assets, player);
    player
}

#[derive(Actionlike, PartialEq, Eq, Clone, Copy, Hash, Debug, Reflect)]
pub enum PlayerActions {
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    Attack,
    Dash,
    Smoke,
    /// Something with a price, lying in front of him.
    Take,
}

impl PlayerActions {
    pub const DIRECTIONS: [Self; 4] = [
        Self::MoveUp,
        Self::MoveDown,
        Self::MoveLeft,
        Self::MoveRight,
    ];

    pub fn direction(&self) -> Option<Direction> {
        match self {
            PlayerActions::MoveUp => Some(Direction::North),
            PlayerActions::MoveDown => Some(Direction::South),
            PlayerActions::MoveLeft => Some(Direction::West),
            PlayerActions::MoveRight => Some(Direction::East),
            _ => None,
        }
    }
}

fn default_keybindings() -> InputMap<PlayerActions> {
    //TODO: Check best keybindings
    use PlayerActions::*;
    let mut input_map = InputMap::default();

    input_map
        .insert(PlayerActions::MoveUp, KeyCode::KeyW)
        .insert(MoveDown, KeyCode::KeyS)
        .insert(MoveLeft, KeyCode::KeyA)
        .insert(MoveRight, KeyCode::KeyD)
        .insert(Attack, KeyCode::KeyJ)
        .insert(Attack, MouseButton::Left)
        .insert(Dash, KeyCode::Space)
        .insert(Smoke, KeyCode::KeyK)
        .insert(Take, KeyCode::KeyE)
        .insert(Smoke, MouseButton::Right);

    input_map
}

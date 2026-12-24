use bevy::prelude::*;

use game_states::{ingame::InGamePlugin, loading::LoadingPlugin, menu::MainMenuPlugin};
use helper::KeyMaps;
use stats::*;

mod animation;
mod attack;
mod boss;
mod collision;
mod colors;
mod controller;
mod effects;
mod enemy;
mod floor;
mod game_states;
mod helper;
mod layers;
mod manifest;
mod map;
mod movement;
mod pickup;
mod progression;
mod player;
mod playground;
mod rendering;
mod sorting;
mod state;
mod statistics;
mod stats;

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
enum GameState {
    #[default]
    Loading,
    MainMenu,
    InGame,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))
        .add_plugins(colors::ColorsPlugin)
        .insert_resource(KeyMaps::default())
        .init_state::<GameState>()
        .add_plugins(LoadingPlugin)
        .add_plugins(MainMenuPlugin)
        .add_plugins(InGamePlugin)
        .run();
}

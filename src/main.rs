use bevy::prelude::*;

use game_states::{ingame::InGamePlugin, loading::LoadingPlugin};
use stats::*;

mod animation;
mod attack;
mod boss;
mod collision;
mod colors;
mod controller;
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
mod state;
mod statistics;
mod stats;
#[cfg(any(target_os = "android", test))]
mod touch;

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
enum GameState {
    #[default]
    Loading,
    InGame,
}

#[cfg_attr(target_os = "android", bevy_main)]
fn main() {
    let mut app = App::new();
    #[cfg(not(target_os = "android"))]
    app.add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()));
    #[cfg(target_os = "android")]
    app.add_plugins((touch::phone_plugins(), touch::TouchPlugin));
    app
        .add_plugins(colors::ColorsPlugin)
        .init_state::<GameState>()
        .add_plugins(LoadingPlugin)
        .add_plugins(InGamePlugin)
        .run();
}

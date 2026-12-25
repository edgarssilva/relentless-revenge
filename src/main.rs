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
mod speed;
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
    {
        let mut plugins = DefaultPlugins.set(ImagePlugin::default_nearest());
        if std::env::var_os("RR_LIKE_PHONE").is_some() {
            plugins = plugins.set(speed::render_plugin());
            // Bevy never sorts lights on the chip of a phone.
            app.add_systems(PreStartup, |mut lights: ResMut<bevy::light::cluster::GlobalClusterSettings>| {
                lights.gpu_clustering = None;
            });
        }
        app.add_plugins((plugins, speed::SpeedPlugin));
    }
    #[cfg(target_os = "android")]
    app.add_plugins((touch::phone_plugins(), touch::TouchPlugin, speed::SpeedPlugin));
    app
        .add_plugins(colors::ColorsPlugin)
        .init_state::<GameState>()
        .add_plugins(LoadingPlugin)
        .add_plugins(InGamePlugin);
    if cfg!(target_os = "android") || std::env::var_os("RR_ONE_CORE").is_some() {
        speed::one_core_each(&mut app);
    }
    app.run();
}

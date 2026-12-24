use bevy::prelude::*;
use leafwing_manifest::asset_state::SimpleAssetState;

use crate::{manifest::DataManifestPlugin, GameState};

pub struct LoadingPlugin;

impl Plugin for LoadingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(DataManifestPlugin)
            .add_systems(OnEnter(GameState::Loading), setup_assets)
            .add_systems(
                Update,
                check_loading_progress.run_if(in_state(GameState::Loading)),
            );
    }
}

#[derive(Resource)]
pub struct GameAssets {
    pub font: Handle<Font>,
}

fn setup_assets(asset_server: Res<AssetServer>, mut commands: Commands) {
    commands.insert_resource(GameAssets {
        font: asset_server.load("BitPotionExt.ttf"),
    });
}

fn check_loading_progress(
    asset_server: Res<AssetServer>,
    game_assets: Res<GameAssets>,
    manifest_state: Res<State<SimpleAssetState>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let manifests_ready = *manifest_state.get() == SimpleAssetState::Ready;

    let assets_ready = asset_server.is_loaded_with_dependencies(&game_assets.font);

    if manifests_ready && assets_ready {
        next_state.set(GameState::InGame);
    }
}

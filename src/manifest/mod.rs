use bevy::prelude::*;
use boss::BossManifest;
use leafwing_manifest::{
    asset_state::SimpleAssetState,
    plugin::{ManifestPlugin, RegisterManifest},
};
use serde::Deserialize;

use self::{enemy::EnemyManifest, floor::DomainManifest, player::PlayerManifest};

pub mod boss;
pub mod enemy;
pub mod floor;
pub mod player;

pub struct DataManifestPlugin;

impl Plugin for DataManifestPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<SimpleAssetState>() //TODO: Check how to handle the loading state
            .add_plugins(ManifestPlugin::<SimpleAssetState>::default())
            .register_manifest::<EnemyManifest>("entities/enemies/data.yaml")
            .register_manifest::<PlayerManifest>("entities/player/player.yaml")
            .register_manifest::<DomainManifest>("domains.yaml")
            .register_manifest::<BossManifest>("entities/enemies/bosses.yaml");
    }
}

#[derive(Debug, Deserialize, PartialEq, Clone)]
#[serde(tag = "type")]
pub enum AttackData {
    Melee { size: Vec2, duration: f32 },
    Ranged { duration: f32, velocity: f32 },
}

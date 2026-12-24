use std::convert::Infallible;

use bevy::prelude::*;
use leafwing_manifest::{
    identifier::Id,
    manifest::{Manifest, ManifestFormat},
};
use serde::Deserialize;

/// What XP buys during a run.
#[derive(Debug, Deserialize, PartialEq, Clone, Copy)]
pub struct Growth {
    pub xp_curve: u32,
    pub level_health: u32,
    pub level_damage: f32,
    pub level_speed: u32,
    pub level_heal: f32,
}

#[derive(Debug, Deserialize, PartialEq)]
pub struct PlayerData {
    pub health: u32,
    pub damage: u32,
    pub crit_chance: f64,
    pub crit_multiplier: f32,
    pub speed: u32,
    pub cooldown: u32,
    pub xp: u32,
    #[serde(flatten)]
    pub growth: Growth,
}

#[derive(Debug, Asset, TypePath, Deserialize)]
pub struct RawPlayerManifest(PlayerData);

#[derive(Debug, Resource, PartialEq)]
pub struct PlayerManifest {
    pub player_data: PlayerData,
}

impl Manifest for PlayerManifest {
    type Item = PlayerData;
    type RawItem = PlayerData;
    type RawManifest = RawPlayerManifest;

    type ConversionError = Infallible;

    const FORMAT: ManifestFormat = ManifestFormat::Yaml;

    fn from_raw_manifest(
        RawPlayerManifest(mut player_data): Self::RawManifest,
        _world: &mut World,
    ) -> Result<Self, Self::ConversionError> {
        player_data.crit_chance = player_data.crit_chance.clamp(0.0, 1.0);
        player_data.crit_multiplier = player_data.crit_multiplier.max(1.0);

        Ok(PlayerManifest { player_data })
    }

    fn get(&self, _id: Id<Self::Item>) -> Option<&Self::Item> {
        Some(&self.player_data)
    }
}

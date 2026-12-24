use std::convert::Infallible;

use bevy::{platform::collections::HashMap, prelude::*};
use leafwing_manifest::{
    identifier::Id,
    manifest::{Manifest, ManifestFormat},
};
use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
pub struct BossData {
    pub name: String,
    pub health: u32,
    pub damage: u32,
    pub xp: u32,
    pub hitbox: Vec2,
}

#[derive(Debug, Asset, TypePath, Deserialize)]
pub struct RawBossManifest {
    bosses: Vec<BossData>,
}

#[derive(Debug, Resource)]
pub struct BossManifest {
    pub bosses: HashMap<Id<BossData>, BossData>,
}

impl Manifest for BossManifest {
    type Item = BossData;
    type RawItem = BossData;
    type RawManifest = RawBossManifest;

    type ConversionError = Infallible;

    const FORMAT: ManifestFormat = ManifestFormat::Yaml;

    fn from_raw_manifest(
        raw_manifest: Self::RawManifest,
        _world: &mut World,
    ) -> Result<Self, Self::ConversionError> {
        let bosses = raw_manifest
            .bosses
            .into_iter()
            .map(|boss| (Id::from_name(&boss.name), boss))
            .collect();

        Ok(BossManifest { bosses })
    }

    fn get(&self, id: Id<Self::Item>) -> Option<&Self::Item> {
        self.bosses.get(&id)
    }
}

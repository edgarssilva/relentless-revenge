use std::convert::Infallible;

use bevy::{platform::collections::HashMap, prelude::*};
use leafwing_manifest::{
    identifier::Id,
    manifest::{Manifest, ManifestFormat},
};
use serde::Deserialize;

use super::AttackData;

fn default_contact_damage() -> u32 {
    3
}

#[derive(Debug, Deserialize, PartialEq)]
pub struct EnemyData {
    pub name: String,
    pub health: u32,
    pub damage: u32,
    #[serde(default = "default_contact_damage")]
    pub contact_damage: u32,
    pub speed: u32,
    pub cooldown: u32,
    pub xp: u32,
    #[serde(default)]
    pub money: u32,
    pub attack: AttackData,
}

#[derive(Debug, Asset, TypePath, Deserialize)]
pub struct RawEnemyManifest {
    enemies: Vec<EnemyData>,
}

#[derive(Debug, Resource, PartialEq)]
pub struct EnemyManifest {
    pub enemies: HashMap<Id<EnemyData>, EnemyData>,
}

impl Manifest for EnemyManifest {
    type Item = EnemyData;
    type RawItem = EnemyData;
    type RawManifest = RawEnemyManifest;

    type ConversionError = Infallible;

    const FORMAT: ManifestFormat = ManifestFormat::Yaml;

    fn from_raw_manifest(
        raw_manifest: Self::RawManifest,
        _world: &mut World,
    ) -> Result<Self, Self::ConversionError> {
        let enemies = raw_manifest
            .enemies
            .into_iter()
            .map(|enemy| (Id::from_name(&enemy.name), enemy))
            .collect();

        Ok(EnemyManifest { enemies })
    }

    fn get(&self, id: Id<Self::Item>) -> Option<&Self::Item> {
        self.enemies.get(&id)
    }
}

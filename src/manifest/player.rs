use std::convert::Infallible;

use bevy::{
    asset::{Asset, Handle},
    ecs::resource::Resource,
    image::{Image, TextureAtlasLayout},
    math::Vec2,
    reflect::TypePath,
};

use bevy_spritesheet_animation::spritesheet::Spritesheet;
use leafwing_manifest::manifest::{Manifest, ManifestFormat};
use serde::{Deserialize, Serialize};

use crate::animation::DirectionalAnimations;

use super::{
    load_directional_animations, load_texture_data, RawDirectionalAnimationData, RawTextureData,
};

/// What XP buys during a run.
#[derive(Debug, Serialize, Deserialize, PartialEq, Clone, Copy)]
pub struct Growth {
    pub xp_curve: u32,
    pub level_health: u32,
    pub level_damage: f32,
    pub level_speed: u32,
    pub level_heal: f32,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct RawPlayerData {
    size: Vec2,
    health: u32,
    damage: u32,
    crit_chance: f64,
    crit_multiplier: f32,
    speed: u32,
    cooldown: u32,
    xp: u32,
    #[serde(flatten)]
    growth: Growth,
    hitbox: Vec2,
    feet_offset: Option<f32>,
    texture: RawTextureData,
    animations: Vec<RawDirectionalAnimationData>,
}

#[derive(Debug, PartialEq)]
pub struct PlayerData {
    pub size: Vec2,
    pub health: u32,
    pub damage: u32,
    pub crit_chance: f64,
    pub crit_multiplier: f32,
    pub speed: u32,
    pub cooldown: u32,
    pub xp: u32,
    pub growth: Growth,
    pub hitbox: Vec2,
    pub feet_offset: Option<f32>,
    pub texture: Handle<Image>,
    pub atlas: Handle<TextureAtlasLayout>,
    pub animations: DirectionalAnimations,
}

#[derive(Debug, Asset, TypePath, Serialize, Deserialize, PartialEq)]
pub struct RawPlayerManifest(RawPlayerData);

#[derive(Debug, Resource, PartialEq)]
pub struct PlayerManifest {
    pub player_data: PlayerData,
}

impl Manifest for PlayerManifest {
    type RawManifest = RawPlayerManifest;

    type RawItem = RawPlayerData;

    type Item = PlayerData;

    type ConversionError = Infallible;

    const FORMAT: ManifestFormat = ManifestFormat::Yaml;

    fn from_raw_manifest(
        raw_manifest: Self::RawManifest,
        world: &mut bevy::prelude::World,
    ) -> Result<Self, Self::ConversionError> {
        let raw_data = raw_manifest.0;

        let (texture, atlas) = load_texture_data(&raw_data.texture, world);

        let spritesheet = Spritesheet::new(
            &texture,
            raw_data.texture.columns as usize,
            raw_data.texture.rows as usize,
        );

        let player_data = PlayerData {
            size: raw_data.size,
            health: raw_data.health,
            damage: raw_data.damage,
            crit_chance: raw_data.crit_chance.clamp(0.0, 1.0),
            crit_multiplier: raw_data.crit_multiplier.max(1.0),
            speed: raw_data.speed,
            cooldown: raw_data.cooldown,
            xp: raw_data.xp,
            growth: raw_data.growth,
            hitbox: raw_data.hitbox,
            feet_offset: raw_data.feet_offset,
            texture,
            atlas,
            animations: load_directional_animations(&spritesheet, &raw_data.animations, world),
        };

        Ok(PlayerManifest { player_data })
    }

    fn get(&self, _id: leafwing_manifest::identifier::Id<Self::Item>) -> Option<&Self::Item> {
        Some(&self.player_data)
    }
}

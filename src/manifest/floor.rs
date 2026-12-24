use std::{
    collections::BTreeMap,
    io::{Error, ErrorKind},
};

use bevy::{
    asset::Asset, ecs::resource::Resource, platform::collections::HashMap, reflect::TypePath,
};
use leafwing_manifest::{
    identifier::Id,
    manifest::{Manifest, ManifestFormat},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize, PartialEq, Clone, Copy)]
pub enum EnemyPalette {
    #[default]
    Keep,
    Choir,
    Kiln,
    Crown,
    Cathedral,
    Crypt,
    Garden,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct DomainData {
    pub name: String,
    pub floors: (u32, u32),
    pub generation: Vec<GenerationStage>,
    pub boss: String, //Boss name
    pub boss_health: f32,
    pub boss_damage: f32,
    #[serde(default)]
    pub elites: Vec<(u32, String)>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
#[serde(deny_unknown_fields)]
pub struct GenerationStage {
    pub start: u32,
    pub profile: String,
    #[serde(default)]
    pub curve: Curve,
    #[serde(default)]
    pub overrides: ProfileOverrides,
}

#[derive(Debug, Default, Serialize, Deserialize, PartialEq, Clone)]
#[serde(deny_unknown_fields)]
pub struct ProfileOverrides {
    pub rooms: Option<(u32, u32)>,
    pub room_radius: Option<(i32, i32)>,
    pub bridge_width: Option<(i32, i32)>,
    pub bridge_length: Option<(i32, i32)>,
    pub turn_percent: Option<u8>,
    pub narrow_percent: Option<u8>,
    pub enemies_per_room: Option<(u32, u32)>,
}

impl ProfileOverrides {
    fn apply(&self, base: GenerationProfile) -> GenerationProfile {
        GenerationProfile {
            rooms: self.rooms.unwrap_or(base.rooms),
            room_radius: self.room_radius.unwrap_or(base.room_radius),
            bridge_width: self.bridge_width.unwrap_or(base.bridge_width),
            bridge_length: self.bridge_length.unwrap_or(base.bridge_length),
            turn_percent: self.turn_percent.unwrap_or(base.turn_percent),
            narrow_percent: self.narrow_percent.unwrap_or(base.narrow_percent),
            enemies_per_room: self.enemies_per_room.unwrap_or(base.enemies_per_room),
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize, PartialEq, Clone, Copy)]
pub enum Curve {
    #[default]
    Linear,
    EaseIn,
    EaseOut,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone, Copy)]
#[serde(deny_unknown_fields)]
pub struct GenerationProfile {
    pub rooms: (u32, u32),
    pub room_radius: (i32, i32),
    pub bridge_width: (i32, i32),
    pub bridge_length: (i32, i32),
    pub turn_percent: u8,
    pub narrow_percent: u8,
    pub enemies_per_room: (u32, u32),
}

#[derive(Clone, Copy, Debug)]
pub struct FloorPlan {
    pub profile: GenerationProfile,
    pub rooms: f32,
    pub enemies_per_room: f32,
}

impl GenerationProfile {
    fn valid(&self) -> bool {
        let (min, max) = self.room_radius;
        min >= 2
            && min <= max
            && self.rooms.0 >= 2
            && self.rooms.1 >= 2
            && self.bridge_width.0 >= 1
            && self.bridge_width.0 <= self.bridge_width.1
            && self.bridge_width.1 / 2 < min
            && self.bridge_length.0 >= 1
            && self.bridge_length.0 <= self.bridge_length.1
            && self.turn_percent <= 100
            && self.narrow_percent <= 100
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct EnemyRegion {
    pub start: u32,
    pub palette: EnemyPalette,
    pub health: f32,
    pub damage: f32,
    pub enemies: Vec<(u32, String)>,
}

#[derive(Debug, Asset, TypePath, Serialize, Deserialize, PartialEq)]
pub struct RawDomainManifest {
    domains: Vec<DomainData>,
    generation_profiles: BTreeMap<String, GenerationProfile>,
    #[serde(flatten)]
    transitions: EnemyTransitions,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct EnemyTransitions {
    enemy_regions: Vec<EnemyRegion>,
    previous_region_percent: Vec<u8>,
    next_region_percent: Vec<u8>,
    max_previews: usize,
}

#[derive(Debug, Resource, PartialEq)]
pub struct DomainManifest {
    pub domains: HashMap<Id<DomainData>, DomainData>,
    profiles: BTreeMap<String, GenerationProfile>,
    transitions: EnemyTransitions,
}

pub struct SpawnMix<'a> {
    pub current: &'a EnemyRegion,
    previous: Option<&'a EnemyRegion>,
    next: Option<&'a EnemyRegion>,
    previous_percent: u8,
    next_percent: u8,
    previews_left: usize,
}

impl<'a> SpawnMix<'a> {
    // Preview the Kiln two floors ahead, then spread heat across its first five floors.
    pub(crate) fn kiln_heat(&self, floor: u32) -> f32 {
        if self.current.palette == EnemyPalette::Kiln {
            return 0.5 + 0.125 * floor.saturating_sub(self.current.start).min(4) as f32;
        }
        match self.next {
            Some(next) if next.palette == EnemyPalette::Kiln => {
                match next.start.saturating_sub(floor) {
                    2 => 0.18,
                    1 => 0.34,
                    _ => 0.0,
                }
            }
            _ => 0.0,
        }
    }

    // Roll once per ordinary slot. The preview cap never applies to returning enemies.
    pub fn pick(&mut self, roll: u8) -> &'a EnemyRegion {
        if roll < self.previous_percent {
            return self.previous.unwrap_or(self.current);
        }
        if roll - self.previous_percent < self.next_percent && self.previews_left > 0 {
            if let Some(next) = self.next {
                self.previews_left -= 1;
                return next;
            }
        }
        self.current
    }
}

impl DomainManifest {
    // Stages end just before the next stage or the domain's boss arena.
    pub fn floor_plan(&self, domain: &DomainData, depth: u32) -> FloorPlan {
        let stages = &domain.generation;
        let next = stages.partition_point(|stage| stage.start <= depth);
        let stage = &stages[next - 1];
        let end = stages.get(next).map_or(domain.floors.1, |s| s.start) - 1;
        let t = (depth - stage.start) as f32 / (end - stage.start).max(1) as f32;
        let progress = match stage.curve {
            Curve::Linear => t,
            Curve::EaseIn => t * t,
            Curve::EaseOut => t * (2.0 - t),
        };
        let interpolate = |(a, b): (u32, u32)| a as f32 + (b as f32 - a as f32) * progress;
        let profile = stage.overrides.apply(self.profiles[&stage.profile]);
        FloorPlan {
            profile,
            rooms: interpolate(profile.rooms),
            enemies_per_room: interpolate(profile.enemies_per_room),
        }
    }

    pub fn spawn_mix(&self, floor: u32) -> Option<SpawnMix<'_>> {
        let config = &self.transitions;
        let regions = &config.enemy_regions;
        let index = regions
            .partition_point(|region| region.start <= floor)
            .checked_sub(1)?;
        let current = &regions[index];
        let previous = index.checked_sub(1).map(|i| &regions[i]);
        let next = regions.get(index + 1);
        let previous_percent = previous
            .and_then(|_| {
                config
                    .previous_region_percent
                    .get((floor - current.start) as usize)
            })
            .copied()
            .unwrap_or(0);
        let next_percent = next
            .and_then(|region| {
                // A boss arena has no regular slots. Skip it when counting back
                // from a boundary (e.g. floor 4 previews the region starting on 6).
                let bosses = self
                    .domains
                    .values()
                    .filter(|domain| (floor..region.start).contains(&domain.floors.1))
                    .count();
                let distance = (region.start - floor - 1) as usize;
                config
                    .next_region_percent
                    .get(distance.saturating_sub(bosses))
            })
            .copied()
            .unwrap_or(0);
        Some(SpawnMix {
            current,
            previous,
            next,
            previous_percent,
            next_percent,
            previews_left: config.max_previews,
        })
    }
}

impl Manifest for DomainManifest {
    type RawManifest = RawDomainManifest;

    type RawItem = DomainData;

    type Item = DomainData;

    type ConversionError = Error;

    const FORMAT: ManifestFormat = ManifestFormat::Yaml;

    fn from_raw_manifest(
        raw_manifest: Self::RawManifest,
        _world: &mut bevy::prelude::World,
    ) -> Result<Self, Self::ConversionError> {
        let profiles = raw_manifest.generation_profiles;
        for (name, profile) in &profiles {
            if !profile.valid() {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    format!("Invalid generation ranges in {name}"),
                ));
            }
        }
        for (i, domain) in raw_manifest.domains.iter().enumerate() {
            let stages = &domain.generation;
            let (start, boss) = domain.floors;
            if raw_manifest.domains[..i].iter().any(|other| {
                other.name == domain.name || (other.floors.0 <= boss && start <= other.floors.1)
            }) {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    format!("Duplicate name or overlapping floors for {}", domain.name),
                ));
            }
            if start > boss
                || (start < boss && stages.first().map(|s| s.start) != Some(start))
                || stages.windows(2).any(|s| s[0].start >= s[1].start)
                || stages.iter().any(|s| {
                    s.start >= boss
                        || !profiles
                            .get(&s.profile)
                            .is_some_and(|&base| s.overrides.apply(base).valid())
                })
            {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    format!("Invalid generation stages for {}", domain.name),
                ));
            }
        }
        let domains: HashMap<Id<DomainData>, DomainData> = raw_manifest
            .domains
            .iter()
            .map(|raw| (Id::from_name(&raw.name.as_str()), raw.clone()))
            .collect();

        let mut transitions = raw_manifest.transitions;
        transitions.enemy_regions.sort_by_key(|region| region.start);
        Ok(DomainManifest {
            profiles,
            domains,
            transitions,
        })
    }

    fn get(&self, id: Id<Self::Item>) -> Option<&Self::Item> {
        self.domains.get(&id)
    }
}

#[cfg(test)]
pub(crate) fn shipped_manifest() -> DomainManifest {
    DomainManifest::from_raw_manifest(
        serde_yaml::from_str(include_str!("../../assets/domains.yaml")).unwrap(),
        &mut bevy::prelude::World::new(),
    )
    .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use EnemyPalette::*;

    #[test]
    fn profile_scales_to_later_domains_and_excludes_the_boss() {
        let manifest = shipped_manifest();
        let mut domain = manifest.domains[&Id::from_name("Entrance")].clone();
        domain.floors = (101, 110);
        domain.generation[0].start = 101;
        assert_eq!(manifest.floor_plan(&domain, 101).rooms, 2.0);
        assert_eq!(manifest.floor_plan(&domain, 105).rooms, 3.0);
        assert_eq!(manifest.floor_plan(&domain, 109).rooms, 4.0);
        domain.generation[0].curve = Curve::EaseIn;
        assert_eq!(manifest.floor_plan(&domain, 105).rooms, 2.5);
        domain.floors.1 = 102;
        assert_eq!(manifest.floor_plan(&domain, 101).rooms, 2.0);
    }

    #[test]
    fn overrides_are_local_to_each_stage() {
        let yaml = include_str!("../../assets/domains.yaml").replace(
            "profile: galleries }",
            "profile: courtyard, overrides: { bridge_width: [2, 2], rooms: [4, 6] } }",
        );
        let manifest = DomainManifest::from_raw_manifest(
            serde_yaml::from_str(&yaml).unwrap(),
            &mut bevy::prelude::World::new(),
        )
        .unwrap();
        let entrance = &manifest.domains[&Id::from_name("Entrance")];
        let dungeon = &manifest.domains[&Id::from_name("Dungeon")];
        let base = manifest.floor_plan(entrance, 1);
        let stage = manifest.floor_plan(dungeon, 10);
        assert_eq!(base.profile.bridge_width, (3, 4));
        assert_eq!(stage.profile.bridge_width, (2, 2));
        assert_eq!(stage.profile.room_radius, base.profile.room_radius);
        assert_eq!(stage.rooms, 6.0);
    }

    #[test]
    fn bad_profiles_and_stage_gaps_are_rejected_at_load() {
        let yaml = include_str!("../../assets/domains.yaml");
        for bad in [
            yaml.replace("profile: courtyard", "profile: unknown"),
            yaml.replace(
                "profile: courtyard",
                "profile: courtyard, overrides: { bridge_width: [2, 8] }",
            ),
            yaml.replace("floors: [1, 5]", "floors: [1, 7]"),
            yaml.replace("bridge_width: [3, 4]", "bridge_width: [3, 6]"),
            yaml.replace("start: 1, profile", "start: 2, profile"),
        ] {
            assert!(DomainManifest::from_raw_manifest(
                serde_yaml::from_str(&bad).unwrap(),
                &mut bevy::prelude::World::new()
            )
            .is_err());
        }
    }

    #[test]
    fn kiln_transition_tracks_the_region_and_stops_at_the_crown() {
        let mut domains = shipped_manifest();
        for start in [11, 12] {
            domains.transitions.enemy_regions[2].start = start;
            let heat = |floor| domains.spawn_mix(floor).unwrap().kiln_heat(floor);
            assert_eq!(heat(start - 3), 0.0);
            assert!(heat(start - 2) > 0.0);
            assert_eq!(heat(start), 0.5);
            assert!((start - 2..15).all(|n| heat(n) < heat(n + 1)));
            if start == 11 {
                assert_eq!(heat(15), 1.0);
            }
            assert_eq!(heat(16), 0.0);
        }
    }

    #[test]
    fn exact_roll_counts_fade_in_both_directions_and_skip_the_boss() {
        let manifest = shipped_manifest();
        for (floor, expected) in [
            (1, [100, 0, 0, 0, 0, 0, 0]),
            (3, [98, 2, 0, 0, 0, 0, 0]),
            (4, [95, 5, 0, 0, 0, 0, 0]),
            (6, [40, 60, 0, 0, 0, 0, 0]),
            (7, [20, 80, 0, 0, 0, 0, 0]),
            (8, [8, 92, 0, 0, 0, 0, 0]),
            (9, [0, 98, 2, 0, 0, 0, 0]),
            (10, [0, 95, 5, 0, 0, 0, 0]),
            (11, [0, 40, 60, 0, 0, 0, 0]),
            (16, [0, 0, 40, 60, 0, 0, 0]),
            (18, [0, 0, 8, 90, 2, 0, 0]),
            (19, [0, 0, 0, 95, 5, 0, 0]),
            (21, [0, 0, 0, 40, 60, 0, 0]),
            (23, [0, 0, 0, 8, 90, 2, 0]),
            (24, [0, 0, 0, 0, 95, 5, 0]),
            (26, [0, 0, 0, 0, 40, 60, 0]),
            (28, [0, 0, 0, 0, 8, 90, 2]),
            (29, [0, 0, 0, 0, 0, 95, 5]),
            (31, [0, 0, 0, 0, 0, 40, 60]),
            (34, [0, 0, 0, 0, 0, 0, 100]),
        ] {
            let mut counts = [0; 7];
            // First roll on a fresh floor so the preview cap cannot skew the odds.
            for roll in 0..100 {
                let palette = manifest.spawn_mix(floor).unwrap().pick(roll).palette;
                counts[palette as usize] += 1;
            }
            assert_eq!(counts, expected, "floor {floor}");
        }
    }

    #[test]
    fn previews_are_optional_and_capped_per_floor() {
        let manifest = shipped_manifest();
        let mut mix = manifest.spawn_mix(4).unwrap();
        assert_eq!(mix.pick(99).palette, Keep);
        assert_eq!(mix.pick(0).palette, Choir);
        assert_eq!(mix.pick(0).palette, Choir);
        assert_eq!(mix.pick(0).palette, Keep);
        let mut next = manifest.spawn_mix(6).unwrap();
        assert!((0..10).all(|_| next.pick(0).palette == Keep));
    }
}

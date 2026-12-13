use bevy::{gltf::GltfAssetLabel, platform::collections::HashMap, prelude::*};
use std::f32::consts::{FRAC_PI_2, TAU};
use turborand::{rng::Rng, SeededCore, TurboRand};

use super::{
    generation::{tile_pos_to_world_2d, MapResource, MAP_HEIGHT},
    map::TileVariant,
};
use crate::rendering::ToonMaterial;

const EDGE_PIECES: [&str; 4] = [
    "models/pillars/fallen_shaft.glb",
    "models/pillars/capital.glb",
    ARCH,
    RUBBLE,
];
const ARCH: &str = "models/pillars/arch.glb";
const RUBBLE: &str = "models/pillars/rubble.glb";

#[derive(Debug, PartialEq)]
pub(super) struct Debris {
    asset: &'static str,
    heading: f32,
    scale: f32,
    drift: Vec2,
}

pub(super) fn scatter(map: &MapResource, seed: u64, spawn: Vec2) -> HashMap<IVec2, Debris> {
    let rng = Rng::with_seed(seed);
    let mut pieces = HashMap::new();
    // Stable ordering before shuffling keeps placement independent of hash iteration.
    let mut candidates: Vec<_> = map
        .tiles
        .values()
        .filter(|tile| {
            tile.walkable
                && matches!(tile.variant, TileVariant::Standard)
                && !map.has_pillar(tile.pos)
                && tile_pos_to_world_2d(tile.pos).distance(spawn) >= 15.0
                && map
                    .blueprint
                    .rooms
                    .iter()
                    .all(|room| (tile.pos - room.pos).abs().max_element() > 1)
        })
        .collect();
    candidates
        .sort_unstable_by_key(|tile| (tile.empty_neighbors.is_empty(), tile.pos.x, tile.pos.y));
    // Give the ledge first pick of space, then allow occasional small interior chips.
    let interior = candidates.partition_point(|tile| !tile.empty_neighbors.is_empty());
    rng.shuffle(&mut candidates[..interior]);
    rng.shuffle(&mut candidates[interior..]);
    for tile in candidates {
        let edge = !tile.empty_neighbors.is_empty();
        let chance = if edge { 0.28 } else { 0.045 };
        if rng.f32() >= chance {
            continue;
        }
        if (-1..=1).any(|x| (-1..=1).any(|y| pieces.contains_key(&(tile.pos + IVec2::new(x, y))))) {
            continue;
        }
        let (asset, heading, drift) = if edge {
            let outward = tile.empty_neighbors[rng.usize(..tile.empty_neighbors.len())].vec();
            let turn = if rng.bool() { FRAC_PI_2 } else { -FRAC_PI_2 };
            (
                EDGE_PIECES[rng.usize(..EDGE_PIECES.len())],
                outward.to_angle() + turn + (rng.f32() - 0.5) * 0.85,
                outward * 0.9 + outward.perp() * (rng.f32() - 0.5),
            )
        } else {
            let angle = rng.f32() * TAU;
            (RUBBLE, angle, Vec2::from_angle(angle) * 2.8)
        };
        let scale = if edge { 0.97 + 0.24 * rng.f32() } else { 0.65 };
        pieces.insert(
            tile.pos,
            Debris {
                asset,
                heading,
                scale,
                drift,
            },
        );
    }
    pieces
}

impl Debris {
    // Parent to the nearest moving patch so a shockwave carries the fragments.
    pub(super) fn on_patch(&self, patch: Vec2) -> bool {
        patch.signum() == self.drift.signum()
    }

    pub(super) fn bundle(
        &self,
        patch: Vec2,
        assets: &AssetServer,
        stone: &Handle<ToonMaterial>,
        rust: &Handle<ToonMaterial>,
    ) -> impl Bundle {
        let mesh = GltfAssetLabel::Primitive {
            mesh: 0,
            primitive: 0,
        }
        .from_asset(self.asset);
        let material = if matches!(self.asset, RUBBLE | ARCH) {
            stone
        } else {
            rust
        };
        (
            Mesh3d(assets.load(mesh)),
            MeshMaterial3d(material.clone()),
            Transform::from_translation((self.drift - patch).extend(MAP_HEIGHT * 0.5))
                .with_rotation(
                    Quat::from_rotation_z(self.heading) * Quat::from_rotation_x(FRAC_PI_2),
                )
                .with_scale(Vec3::splat(self.scale)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::map::{Bridge, Map, Room};

    #[test]
    fn seeded_debris_favors_edges_and_keeps_routes_open() {
        let map = MapResource::new(Map {
            rooms: vec![Room::new(IVec2::ZERO, 4), Room::new(IVec2::new(12, 0), 4)],
            bridges: vec![Bridge::new((0..=12).map(|x| IVec2::new(x, 0)).collect())],
        });
        let spawn = Vec2::new(0.0, -34.0);
        let mut edges = 0;
        let mut interiors = 0;
        for seed in 0..64 {
            let pieces = scatter(&map, seed, spawn);
            assert_eq!(pieces, scatter(&map, seed, spawn));
            for (&pos, piece) in &pieces {
                let center = tile_pos_to_world_2d(pos);
                let tile = map.get_tile(center.as_ivec2()).unwrap();
                assert!(matches!(tile.variant, TileVariant::Standard));
                assert!(!map.has_pillar(pos) && center.distance(spawn) >= 15.0);
                assert!(map
                    .blueprint
                    .rooms
                    .iter()
                    .all(|room| (room.pos - pos).abs().max_element() > 1));
                assert!(pieces
                    .keys()
                    .all(|&other| other == pos || (other - pos).abs().max_element() > 1));
                if tile.empty_neighbors.is_empty() {
                    interiors += 1;
                    assert_eq!(piece.asset, RUBBLE);
                } else {
                    edges += 1;
                }
            }
        }
        assert!(interiors > 0 && edges > 3 * interiors);
    }
}

use bevy::{light::NotShadowCaster, prelude::*};
use turborand::{rng::Rng, SeededCore, TurboRand};

use super::{debris::Debris, generation::MapResource, map::TileVariant};
use crate::{
    colors::Pick,
    manifest::floor::EnemyPalette,
    rendering::{
        lights::{Emitter, PixelLight},
        toon_material, ToonMaterial, ToonRamp,
    },
};
use bevy::platform::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Lamp {
    Torch,
    Candles,
    Mushrooms,
}

pub(super) fn scatter(
    map: &MapResource,
    debris: &HashMap<IVec2, Debris>,
    palette: EnemyPalette,
    seed: u64,
) -> HashMap<IVec2, Lamp> {
    let pattern = match palette {
        EnemyPalette::Keep => [Lamp::Torch, Lamp::Candles, Lamp::Torch, Lamp::Candles],
        EnemyPalette::Choir => [
            Lamp::Mushrooms,
            Lamp::Candles,
            Lamp::Mushrooms,
            Lamp::Mushrooms,
        ],
        _ => return HashMap::new(),
    };
    let rng = Rng::with_seed(seed ^ 0xab05_e092);
    let mut spots = HashMap::new();
    for room in &map.blueprint.rooms {
        let mut edges = Vec::new();
        for side in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
            edges.clear();
            for offset in 1 - room.radius..room.radius {
                let pos = room.pos + side * room.radius + IVec2::new(-side.y, side.x) * offset;
                let Some(tile) = map.get_tile(pos * super::generation::TILE_SIZE as i32) else {
                    continue;
                };
                if tile.walkable
                    && !tile.empty_neighbors.is_empty()
                    && matches!(tile.variant, TileVariant::Standard)
                    && !debris.contains_key(&pos)
                    && !map.has_pillar(pos)
                    && !spots
                        .keys()
                        .any(|other: &IVec2| (pos - *other).abs().max_element() < 3)
                {
                    edges.push(pos);
                }
            }
            if !edges.is_empty() {
                let pos = edges[rng.usize(..edges.len())];
                spots.insert(pos, pattern[spots.len() % pattern.len()]);
            }
        }
    }
    spots
}

pub(super) struct LampKit {
    cube: Handle<Mesh>,
    iron: Handle<ToonMaterial>,
    brass: Handle<ToonMaterial>,
    wax: Handle<ToonMaterial>,
    cap: Handle<ToonMaterial>,
}

impl LampKit {
    pub fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<ToonMaterial>) -> Self {
        Self {
            cube: meshes.add(Cuboid::default()),
            iron: materials.add(toon_material(ToonRamp::Charcoal)),
            brass: materials.add(toon_material(ToonRamp::Rust)),
            wax: materials.add(toon_material(ToonRamp::Ivory)),
            cap: materials.add(toon_material(ToonRamp::Tide)),
        }
    }

    pub fn place(&self, parent: &mut ChildSpawnerCommands, lamp: Lamp, base: Vec3) {
        let mut block = |offset: Vec3, size: Vec3, material: &Handle<ToonMaterial>| {
            parent.spawn((
                Mesh3d(self.cube.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(base + offset).with_scale(size),
                NotShadowCaster,
            ));
        };
        let mut sources: Vec<(Vec3, Emitter, Pick, f32)> = Vec::new();
        match lamp {
            Lamp::Torch => {
                for (z, width, height, material) in [
                    (0.35, 2.4, 0.7, &self.iron),
                    (0.9, 1.65, 0.5, &self.brass),
                    (3.0, 0.78, 4.0, &self.iron),
                    (4.8, 1.55, 0.55, &self.brass),
                    (5.4, 2.1, 0.8, &self.iron),
                    (5.9, 2.5, 0.35, &self.brass),
                ] {
                    block(Vec3::Z * z, Vec3::new(width, width, height), material);
                }
                sources.push((
                    Vec3::Z * 7.0,
                    Emitter::Flame,
                    |c| c.lights.torch,
                    15.0,
                ));
            }
            Lamp::Candles => {
                for (x, y, h) in [(-0.9, -0.5, 1.5), (0.0, 0.0, 2.55), (1.2, 0.42, 1.1)] {
                    let foot = Vec3::new(x, y, 0.0);
                    block(foot + Vec3::Z * h * 0.5, Vec3::new(0.7, 0.7, h), &self.wax);
                    sources.push((
                        foot + Vec3::Z * (h + 0.4),
                        Emitter::Wick,
                        |c| c.lights.candle,
                        6.5,
                    ));
                }
            }
            Lamp::Mushrooms => {
                for (x, y, h, w) in [
                    (-1.3, -0.45, 1.35, 1.45),
                    (0.0, 0.0, 2.45, 2.4),
                    (1.55, 0.6, 1.03, 1.1),
                ] {
                    let foot = Vec3::new(x, y, 0.0);
                    block(
                        foot + Vec3::Z * h * 0.5,
                        Vec3::new(w * 0.27, w * 0.27, h),
                        &self.wax,
                    );
                    block(foot + Vec3::Z * h, Vec3::new(w, w, 0.5), &self.cap);
                    block(
                        foot + Vec3::Z * (h + 0.38),
                        Vec3::new(w * 0.63, w * 0.63, 0.45),
                        &self.cap,
                    );
                }
                sources.push((
                    Vec3::Z * 3.1,
                    Emitter::Spore,
                    |c| c.lights.mushroom,
                    8.0,
                ));
            }
        }
        for (offset, kind, color, radius) in sources {
            parent.spawn((
                Transform::from_translation(base + offset),
                kind,
                PixelLight {
                    color,
                    toward: None,
                    radius,
                    intensity: 1.0,
                },
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::{
        debris,
        map::{Map, Room},
    };

    #[test]
    fn lamps_stay_on_clear_edges_and_follow_the_region() {
        let map = MapResource::new(Map {
            rooms: vec![Room::new(IVec2::ZERO, 4)],
            bridges: Vec::new(),
        });
        for seed in 0..16 {
            let pieces = debris::scatter(&map, seed, Vec2::ZERO);
            for (palette, expected) in [
                (EnemyPalette::Keep, Lamp::Torch),
                (EnemyPalette::Choir, Lamp::Mushrooms),
            ] {
                let spots = scatter(&map, &pieces, palette, seed);
                assert_eq!(spots, scatter(&map, &pieces, palette, seed));
                assert!(spots.values().any(|lamp| *lamp == expected));
                for &pos in spots.keys() {
                    assert_eq!(pos.abs().max_element(), 4);
                    assert!(!map.has_pillar(pos) && !pieces.contains_key(&pos));
                }
            }
            assert!(scatter(&map, &pieces, EnemyPalette::Kiln, seed).is_empty());
        }
    }
}

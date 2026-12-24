use bevy::{gltf::GltfAssetLabel, light::NotShadowCaster, prelude::*};
use std::f32::consts::FRAC_PI_2;
use turborand::{rng::Rng, SeededCore, TurboRand};

use super::generation::{tile_pos_to_world_2d, MapResource, TileMarker, MAP_HEIGHT, TILE_SIZE};
use crate::{layers::world_z, movement::direction::Direction, rendering::ToonMaterial};

fn exposed_pair(map: &MapResource, first: IVec2, side: Direction) -> bool {
    let second = first + side.vec().as_ivec2().perp();
    [first, second].into_iter().all(|tile| {
        map.get_tile(tile_pos_to_world_2d(tile).as_ivec2())
            .is_some_and(|t| t.empty_neighbors.contains(&side))
    })
}

pub(super) fn spawn(
    commands: &mut Commands,
    assets: &AssetServer,
    map: &MapResource,
    material: Handle<ToonMaterial>,
    seed: u64,
    shattered: bool,
) {
    let rng = Rng::with_seed(seed);
    let (gap, broken) = if shattered {
        (0.53, 0.40)
    } else {
        (0.16, 0.33)
    };
    for room in &map.blueprint.rooms {
        for &side in Direction::values().iter() {
            let normal = side.vec().as_ivec2();
            let tangent = normal.perp();
            let wall = room.pos + normal * room.radius;
            // Each bay needs two consecutive exposed tiles. Skip clipped corners and bridges.
            for i in (1 - room.radius..room.radius - 1).step_by(2) {
                let first = wall + tangent * i;
                if !exposed_pair(map, first, side) {
                    continue;
                }
                let roll = rng.f32();
                let path = if shattered && roll < 0.26 {
                    "models/pillars/suspended.glb"
                } else if roll < gap {
                    continue;
                } else if roll < gap + broken {
                    "models/pillars/broken_vault.glb"
                } else {
                    "models/pillars/vault.glb"
                };
                let center = tile_pos_to_world_2d(first)
                    + tangent.as_vec2() * TILE_SIZE * 0.5
                    + normal.as_vec2() * (TILE_SIZE * 0.5 - 2.0);
                let heading = tangent.as_vec2().to_angle()
                    + if rng.bool() {
                        std::f32::consts::PI
                    } else {
                        0.0
                    };
                let mesh = GltfAssetLabel::Primitive {
                    mesh: 0,
                    primitive: 0,
                }
                .from_asset(path);
                commands.spawn((
                    TileMarker,
                    NotShadowCaster,
                    Mesh3d(assets.load(mesh)),
                    MeshMaterial3d(material.clone()),
                    Transform::from_translation(center.extend(world_z::MAP - MAP_HEIGHT))
                        .with_rotation(
                            Quat::from_rotation_z(heading) * Quat::from_rotation_x(FRAC_PI_2),
                        ),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::map::{Bridge, Map, Room};

    #[test]
    fn both_halves_of_a_bay_need_an_open_ledge() {
        let map = MapResource::new(Map {
            rooms: vec![Room::new(IVec2::ZERO, 4)],
            bridges: vec![Bridge::new(vec![IVec2::new(5, 0)])],
        });
        for y in -4..=3 {
            assert_eq!(
                exposed_pair(&map, IVec2::new(4, y), Direction::East),
                matches!(y, -3 | -2 | 1 | 2),
                "bay starting at y={y}"
            );
        }
    }
}

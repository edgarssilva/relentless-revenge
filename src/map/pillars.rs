use bevy::gltf::GltfAssetLabel;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

use crate::layers::world_z;
use crate::rendering::ToonMaterial;

use super::generation::tile_pos_to_world_2d;
use super::map::{Map, Tile, TileVariant};

// Approximate the chamfered plinth and leave loose rubble walkable.
const PLAYER_CLEARANCE: f32 = 8.5;

#[derive(Component)]
pub(crate) struct PillarProp;

pub(super) struct PillarPlacement {
    tile: IVec2,
    asset: &'static str,
    heading: f32,
}

impl PillarPlacement {
    pub(super) fn starting_room(map: &Map, tiles: &HashMap<IVec2, Tile>) -> Vec<Self> {
        let Some(room) = map.rooms.first() else {
            return Vec::new();
        };
        // Keep the silhouettes apart from the spawn camera and skip tiles
        // where a procedurally generated bridge crosses the room.
        [
            (
                [(2, -1), (1, 0), (0, 1)],
                "models/pillars/pillar_intact.glb",
                0.0,
            ),
            (
                [(-2, -1), (-1, -2), (0, -2)],
                "models/pillars/pillar_fractured.glb",
                0.0,
            ),
            (
                [(2, 2), (1, 2), (2, 1)],
                "models/pillars/pillar_stump.glb",
                0.35,
            ),
        ]
        .into_iter()
        .filter_map(|(offsets, asset, heading)| {
            offsets.into_iter().find_map(|(x, y)| {
                let tile = room.pos + IVec2::new(x, y);
                let floor = tiles.get(&tile_pos_to_world_2d(tile).as_ivec2())?;
                (floor.walkable
                    && !floor.is_center
                    && matches!(floor.variant, TileVariant::Standard))
                .then_some(Self {
                    tile,
                    asset,
                    heading,
                })
            })
        })
        .collect()
    }

    pub(super) fn occupies(&self, tile: IVec2) -> bool {
        self.tile == tile
    }

    pub(super) fn spawn(
        &self,
        commands: &mut Commands,
        assets: &AssetServer,
        material: Handle<ToonMaterial>,
    ) {
        let mesh = GltfAssetLabel::Primitive {
            mesh: 0,
            primitive: 0,
        }
        .from_asset(self.asset);
        commands.spawn((
            PillarProp,
            Mesh3d(assets.load(mesh)),
            MeshMaterial3d(material),
            // Blender exports glTF Y-up, while the game uses Z-up.
            Transform::from_translation(tile_pos_to_world_2d(self.tile).extend(world_z::MAP))
                .with_rotation(
                    Quat::from_rotation_z(self.heading) * Quat::from_rotation_x(FRAC_PI_2),
                ),
        ));
    }

    pub(super) fn clip_player_move(placements: &[Self], from: Vec2, to: Vec2) -> Vec2 {
        let step = to - from;
        if step == Vec2::ZERO {
            return to;
        }

        let fraction = placements.iter().fold(1.0_f32, |fraction, pillar| {
            let offset = from - tile_pos_to_world_2d(pillar.tile);
            fraction.min(first_contact(offset, step))
        });
        if fraction == 1.0 {
            return to;
        }
        from.lerp(to, fraction)
    }
}

fn first_contact(offset: Vec2, step: Vec2) -> f32 {
    let approach = offset.dot(step);
    if approach >= 0.0 {
        return 1.0;
    }

    let distance = offset.length_squared() - PLAYER_CLEARANCE.powi(2);
    let step_length_squared = step.length_squared();
    let discriminant = approach * approach - step_length_squared * distance;
    if discriminant <= 0.0 {
        return 1.0;
    }

    // First intersection of the movement segment and the clearance circle.
    // Use this form of the quadratic root to retain precision close to contact.
    (distance / (-approach + discriminant.sqrt())).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pillar_sweep_stops_a_dash_and_allows_skimming_or_moving_away() {
        let pillars = [PillarPlacement {
            tile: IVec2::ZERO,
            asset: "unused",
            heading: 0.0,
        }];
        let start = Vec2::new(-20.0, 0.0);
        let contact = Vec2::new(-PLAYER_CLEARANCE, 0.0);
        let end = Vec2::new(20.0, 0.0);
        assert_eq!(
            PillarPlacement::clip_player_move(&pillars, start, end),
            contact
        );
        assert_eq!(
            PillarPlacement::clip_player_move(&pillars, contact, start),
            start
        );
        let skim = Vec2::new(20.0, 9.0);
        assert_eq!(
            PillarPlacement::clip_player_move(&pillars, Vec2::new(-20.0, 9.0), skim),
            skim
        );
    }
}

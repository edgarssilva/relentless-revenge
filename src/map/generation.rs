use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::{light::NotShadowCaster, mesh::primitives::AnnulusMeshBuilder};

use crate::floor::{
    FloorClearedMessage, FloorResource, GenerateFloorMessage, SpawnFloorEntitiesMessage,
};
use crate::layers::world_z;
use crate::manifest::floor::{DomainManifest, EnemyPalette};
use crate::movement::direction::Direction;
use crate::rendering::{stone_material, toon_material, ToonMaterial, ToonRamp};

use crate::map::map::Map;
use crate::map::map::Tile;
use crate::map::map::TileVariant;

use super::{
    pillars::{PillarPlacement, PillarProp},
    walkable::PortalProgress,
};

pub const MAP_HEIGHT: f32 = 8.0;
pub const TILE_SIZE: f32 = 10.0;

pub(super) fn tile_pos_to_world_2d(tile_pos: IVec2) -> Vec2 {
    Vec2::new(tile_pos.x as f32 * TILE_SIZE, tile_pos.y as f32 * TILE_SIZE)
}

#[derive(Default, Resource)]
pub struct MapResource {
    pub blueprint: Map,
    pub tiles: HashMap<IVec2, Tile>,
    pillars: Vec<PillarPlacement>,
}

impl MapResource {
    pub fn new(blueprint: Map) -> Self {
        let tiles = blueprint.generate_tiles();
        let pillars = PillarPlacement::starting_room(&blueprint, &tiles);
        MapResource {
            tiles,
            blueprint,
            pillars,
        }
    }

    pub(super) fn has_pillar(&self, pos: IVec2) -> bool {
        self.pillars.iter().any(|pillar| pillar.occupies(pos))
    }

    pub fn get_tile(&self, pos: IVec2) -> Option<&Tile> {
        self.tiles.get(&pos)
    }

    pub fn tile_to_world_2d(&self, tile: &Tile) -> Vec2 {
        tile_pos_to_world_2d(tile.pos)
    }

    pub fn tile_to_world(&self, tile: &Tile) -> Vec3 {
        self.tile_to_world_2d(tile).extend(world_z::MAP)
    }

    pub fn world_to_tile(&self, world_pos: &Vec2) -> IVec2 {
        (world_pos / TILE_SIZE).round().as_ivec2() * TILE_SIZE as i32
    }

    pub fn get_tile_at_world_pos(&self, world_pos: &Vec2) -> Option<&Tile> {
        let tile_coords = self.world_to_tile(world_pos);
        self.get_tile(tile_coords)
    }

    pub fn get_aprox_tile(&self, world_pos_2d: &Vec2) -> Option<&Tile> {
        self.get_tile(self.world_to_tile(world_pos_2d))
    }

    pub fn exit_position(&self) -> Option<Vec2> {
        self.blueprint
            .rooms
            .last()
            .map(|room| tile_pos_to_world_2d(room.pos))
    }

    pub fn clip_player_move(&self, from: Vec2, to: Vec2) -> Vec2 {
        PillarPlacement::clip_player_move(&self.pillars, from, to)
    }
}

#[derive(Component)]
pub struct TileMarker;

#[derive(Component)]
pub(crate) struct GroundPatch;

#[derive(Component)]
pub struct LevelPortalTile;

#[derive(Component)]
pub struct PlayerSpawnTile;

pub fn build_3d_map_system(
    mut event: MessageReader<GenerateFloorMessage>,
    level: Res<FloorResource>,
    domains: Res<DomainManifest>,
    map_resource: Res<MapResource>,
    portal: Res<PortalProgress>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    assets: Res<AssetServer>,
    old_geometry: Query<Entity, Or<(With<TileMarker>, With<PillarProp>)>>,
    mut event_writer: MessageWriter<SpawnFloorEntitiesMessage>,
) {
    let Some(floor) = event.read().last() else {
        return;
    };
    for entity in &old_geometry {
        commands.entity(entity).despawn();
    }

    let mut player_pos = map_resource
        .blueprint
        .rooms
        .first()
        .map(|room| tile_pos_to_world_2d(room.pos))
        .unwrap_or(Vec2::ZERO);
    let mut spawn_rooms = vec![Vec::new(); map_resource.blueprint.rooms.len()];
    let portal_pos = map_resource.exit_position().unwrap_or(Vec2::ZERO);
    if portal.boss_locked {
        player_pos -= Vec2::Y * 34.0;
    }

    let standard_mesh = meshes.add(Cuboid::new(TILE_SIZE, TILE_SIZE, MAP_HEIGHT));
    let patch_size = TILE_SIZE / 2.0;
    let patch_mesh = meshes.add(Cuboid::new(patch_size, patch_size, MAP_HEIGHT));
    let stone_seed = (floor.seed ^ (floor.seed >> 32)) as u32;
    // Follow the resident region, independent of which visitors actually spawned.
    let mix = domains.spawn_mix(level.floor);
    let kiln_heat = mix.as_ref().map_or(0.0, |mix| mix.kiln_heat(level.floor));
    let region = mix.map(|mix| mix.current);
    let palette = region.map_or(EnemyPalette::Keep, |r| r.palette);
    let mut stone_materials = HashMap::new();
    let pillar_material = materials.add(toon_material(ToonRamp::Rust));
    let rubble_material = materials.add(toon_material(ToonRamp::Charcoal));
    let debris = super::debris::scatter(&map_resource, floor.seed, player_pos);
    let lamps = super::lamps::scatter(&map_resource, &debris, palette, floor.seed);
    let kit = (!lamps.is_empty()).then(|| super::lamps::LampKit::new(&mut meshes, &mut materials));
    let exit_material = materials.add(toon_material(ToonRamp::Moss));

    for tile in map_resource.tiles.values() {
        let world_pos_2d = map_resource.tile_to_world_2d(tile);
        let has_pillar = map_resource.has_pillar(tile.pos);
        let world_pos_3d = world_pos_2d.extend(world_z::MAP - MAP_HEIGHT / 2.0);

        let room_index = map_resource.blueprint.rooms.iter().position(|room| {
            (tile.pos - room.pos).abs().max_element() <= room.radius
        });
        let exit_room = tile.last_room && portal.destination.is_some();
        let is_exit = exit_room && tile.is_center;
        let mut ec = commands.spawn((
            TileMarker,
            Transform::from_translation(world_pos_3d),
            Visibility::default(),
        ));
        if is_exit {
            ec.insert((
                Mesh3d(standard_mesh.clone()),
                MeshMaterial3d(exit_material.clone()),
            ));
        } else {
            // Share the subtle edge shading across tiles with the same open sides.
            let mut edges = 0;
            for side in &tile.empty_neighbors {
                edges |= match side {
                    Direction::WEST => 1,
                    Direction::EAST => 2,
                    Direction::SOUTH => 4,
                    Direction::NORTH => 8,
                };
            }
            // Keep the scorched red masonry on bridges outside the rooms.
            let accented = room_index.is_none() && matches!(tile.variant, TileVariant::Accented);
            let material = stone_materials.entry((accented, edges)).or_insert_with(|| {
                let ramp = if accented { ToonRamp::Rust } else { ToonRamp::Slate };
                materials.add(stone_material(
                    ramp,
                    stone_seed,
                    edges,
                    Vec2::new(TILE_SIZE, MAP_HEIGHT),
                    region,
                    level.floor,
                    kiln_heat,
                ))
            });
            let offset = patch_size / 2.0;
            let piece = debris.get(&tile.pos);
            let lamp = lamps.get(&tile.pos);
            ec.with_children(|tile| {
                if let (Some(kit), Some(lamp)) = (&kit, lamp) {
                    kit.place(tile, *lamp, Vec3::Z * (MAP_HEIGHT * 0.5));
                }
                for (x, y) in [
                    (-offset, -offset),
                    (-offset, offset),
                    (offset, -offset),
                    (offset, offset),
                ] {
                    let mut patch = tile.spawn((
                        GroundPatch,
                        Mesh3d(patch_mesh.clone()),
                        MeshMaterial3d(material.clone()),
                        Transform::from_xyz(x, y, 0.0),
                    ));
                    let center = Vec2::new(x, y);
                    if let Some(piece) = piece.filter(|piece| piece.on_patch(center)) {
                        patch.with_child(piece.bundle(
                            center,
                            &assets,
                            &rubble_material,
                            &pillar_material,
                        ));
                    }
                }
            });
        }

        if tile.spawnable && !has_pillar {
            if let Some(index) = room_index {
                spawn_rooms[index].push(world_pos_2d);
            }
        }

        if tile.is_center {
            if tile.firt_room {
                ec.insert(PlayerSpawnTile);
            }
            if is_exit {
                ec.insert(LevelPortalTile);
            }
        }
    }

    super::foundations::spawn(
        &mut commands, &assets, &map_resource, rubble_material, floor.seed,
        palette == EnemyPalette::Crown,
    );

    for pillar in &map_resource.pillars {
        pillar.spawn(&mut commands, &assets, pillar_material.clone());
    }

    if let Some(position) = portal.destination {
        commands.spawn((
            TileMarker,
            Mesh3d(meshes.add(AnnulusMeshBuilder::new(3.1, 4.4, 32))),
            MeshMaterial3d(materials.add(toon_material(ToonRamp::Ice))),
            Transform::from_translation(position.extend(world_z::MAP + 0.35)),
            NotShadowCaster,
        ));
    }

    event_writer.write(SpawnFloorEntitiesMessage {
        seed: floor.seed,
        spawn_rooms,
        palette,
        kiln_heat,
        player_pos,
        portal_pos,
    });
}

pub fn open_level_portal(mut events: MessageReader<FloorClearedMessage>) {
    if !events.is_empty() {
        //TODO: Set floor tile to red
        events.clear();
    }
}

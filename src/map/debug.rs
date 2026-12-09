use bevy::{asset::RenderAssetUsages, light::NotShadowCaster, mesh::PrimitiveTopology, prelude::*};

use crate::controller::Controlled;
use crate::layers::world_z;
use crate::map::generation::{MapResource, TILE_SIZE};
use crate::player::Player;

const LINE_WIDTH: f32 = 0.45;

#[derive(Component)]
pub(crate) struct TileDebugGrid {
    selection: (Option<IVec2>, Option<IVec2>),
}

pub(crate) fn setup_debug_grid(
    mut commands: Commands,
    map: Res<MapResource>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        TileDebugGrid {
            selection: (None, None),
        },
        Mesh3d(meshes.add(build_grid(&map, None, None))),
        MeshMaterial3d(materials.add(StandardMaterial {
            unlit: true,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, world_z::DEBUG_GRID),
        Visibility::Hidden,
        NotShadowCaster,
    ));
}

pub(crate) fn update_debug_grid(
    keys: Res<ButtonInput<KeyCode>>,
    map: Res<MapResource>,
    player: Query<(&Transform, &Controlled), With<Player>>,
    mut grid: Query<(&mut TileDebugGrid, &mut Visibility, &Mesh3d)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (Ok((transform, controlled)), Ok((mut grid, mut visibility, mesh))) =
        (player.single(), grid.single_mut())
    else {
        return;
    };

    let toggled = keys.just_pressed(KeyCode::F2);
    if toggled {
        visibility.toggle_inherited_hidden();
    }
    if *visibility == Visibility::Hidden {
        return;
    }

    let current_tile = map
        .get_aprox_tile(&transform.translation.xy())
        .map(|tile| tile.pos);
    let next_tile = controlled
        .move_to
        .and_then(|pos| map.get_aprox_tile(&pos))
        .map(|tile| tile.pos);
    let selection = (current_tile, next_tile);
    if !toggled && !map.is_changed() && grid.selection == selection {
        return;
    }

    grid.selection = selection;
    if let Some(mut mesh) = meshes.get_mut(&mesh.0) {
        *mesh = build_grid(&map, current_tile, next_tile);
    }
}

fn build_grid(map: &MapResource, current_tile: Option<IVec2>, next_tile: Option<IVec2>) -> Mesh {
    let mut grid = GridMesh::default();
    // Inset each tile's frame so adjacent tiles don't draw competing coplanar strips.
    let half = TILE_SIZE / 2.0 - LINE_WIDTH * 0.75;

    for tile in map.tiles.values() {
        let center = map.tile_to_world_2d(tile);
        let corners = [
            center + Vec2::new(-half, half),
            center + Vec2::new(half, half),
            center + Vec2::new(half, -half),
            center + Vec2::new(-half, -half),
        ];

        let color = if current_tile == Some(tile.pos) {
            Color::srgb(1.0, 0.95, 0.1)
        } else if next_tile == Some(tile.pos) {
            Color::srgb(0.1, 0.95, 1.0)
        } else if tile.walkable {
            Color::srgb(0.0, 0.9, 0.9)
        } else {
            Color::srgb(1.0, 0.2, 0.2)
        };

        for index in 0..corners.len() {
            grid.line(corners[index], corners[(index + 1) % corners.len()], color);
        }
        if current_tile == Some(tile.pos) {
            grid.line(corners[0], corners[2], Color::WHITE);
            grid.line(corners[1], corners[3], Color::WHITE);
        }
    }

    grid.into_mesh()
}

#[derive(Default)]
struct GridMesh {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
}

impl GridMesh {
    fn line(&mut self, start: Vec2, end: Vec2, color: Color) {
        // Ground-plane triangles give every covered fragment a matching scene/prepass depth.
        let side = (end - start).normalize().perp() * (LINE_WIDTH / 2.0);
        let vertices = [
            start - side,
            end - side,
            end + side,
            start - side,
            end + side,
            start + side,
        ];
        self.positions
            .extend(vertices.map(|point| point.extend(0.0).to_array()));
        self.colors.extend([color.to_linear().to_f32_array(); 6]);
    }

    fn into_mesh(self) -> Mesh {
        let normals = vec![[0.0, 0.0, 1.0]; self.positions.len()];
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
    }
}

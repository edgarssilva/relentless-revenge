use bevy::{
    asset::RenderAssetUsages, light::NotShadowCaster, mesh::PrimitiveTopology, prelude::*,
    shape::Rectangle,
};

use bevy::camera::visibility::NoFrustumCulling;
use bevy_rapier2d::prelude::Collider;

use crate::attack::{Attack, CriticalStrike, DaggerSwing};
use crate::colors::colors;
use crate::controller::Controlled;
use crate::enemy::{BodyContact, Enemy, MawState};
use crate::layers::world_z;
use crate::map::generation::{MapResource, TILE_SIZE};
use crate::map::map::TileVariant;
use crate::player::Player;

const LINE_WIDTH: f32 = 0.45;
const OVERLAY_LIFT: f32 = 0.08;

#[derive(Component)]
pub(crate) struct TileDebugGrid {
    selection: (Option<IVec2>, Option<IVec2>),
}

#[derive(Component)]
pub(crate) struct CombatDebugMesh;

pub(crate) fn setup_debug_grid(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let material = materials.add(StandardMaterial {
        unlit: true,
        // Drawn with the effects, or water and the palette would cover the lines.
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    commands
        .spawn((
            TileDebugGrid {
                selection: (None, None),
            },
            Mesh3d(meshes.add(Rectangle::default())),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(0.0, 0.0, world_z::DEBUG_GRID),
            Visibility::Hidden,
            NotShadowCaster,
        ))
        .with_child((
            CombatDebugMesh,
            Mesh3d(meshes.add(GridMesh::default().into_mesh())),
            MeshMaterial3d(material),
            Transform::from_xyz(0.0, 0.0, OVERLAY_LIFT),
            Visibility::Inherited,
            NoFrustumCulling,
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
    let Ok((mut grid, mut visibility, mesh)) = grid.single_mut() else {
        return;
    };

    let toggled = keys.just_pressed(KeyCode::F2);
    if toggled {
        visibility.toggle_inherited_hidden();
    }
    if *visibility == Visibility::Hidden {
        return;
    }

    let (current_tile, next_tile) =
        player
            .single()
            .map_or((None, None), |(transform, controlled)| {
                let current = map
                    .get_tile_at_world_pos(&transform.translation.xy())
                    .map(|tile| tile.pos);
                let next = controlled
                    .move_to
                    .and_then(|pos| map.get_tile_at_world_pos(&pos))
                    .map(|tile| tile.pos);
                (current, next)
            });
    let selection = (current_tile, next_tile);
    if !toggled && !map.is_changed() && grid.selection == selection {
        return;
    }

    grid.selection = selection;
    if let Some(mut mesh) = meshes.get_mut(&mesh.0) {
        *mesh = build_grid(&map, current_tile, next_tile);
    }
}

pub(crate) fn update_combat_debug(
    grid: Query<&Visibility, With<TileDebugGrid>>,
    overlay: Query<&Mesh3d, With<CombatDebugMesh>>,
    colliders: Query<(&GlobalTransform, &Collider, Has<CriticalStrike>, Has<DaggerSwing>), With<Attack>>,
    enemies: Query<(&GlobalTransform, &Collider, &BodyContact, Option<&MawState>), With<Enemy>>,
    map: Res<MapResource>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if grid.single().ok() != Some(&Visibility::Inherited) {
        return;
    }
    let Ok(overlay) = overlay.single() else {
        return;
    };

    let tools = &colors().tools;
    let mut lines = GridMesh::default();
    for (transform, collider, body, maw) in &enemies {
        let center = transform.translation().xy();
        if let Some(ball) = collider.as_ball() {
            lines.capsule(center, center, ball.radius(), tools.body.color());
        }
        if let Some((end, radius, active)) = maw.and_then(|state| state.debug_sweep(&map, center, body)) {
            let color = if active {
                tools.charge.color()
            } else {
                tools.charge_warning.color()
            };
            lines.capsule(center, end, radius, color);
        }
    }

    for (transform, collider, critical, dagger) in &colliders {
        let color = if critical {
            tools.hitbox_critical.color()
        } else {
            tools.hitbox.color()
        };
        if let Some(cuboid) = collider.as_cuboid() {
            let half = cuboid.half_extents();
            let corners = [
                Vec2::new(-half.x, -half.y),
                Vec2::new(half.x, -half.y),
                Vec2::new(half.x, half.y),
                Vec2::new(-half.x, half.y),
            ]
            .map(|corner| transform.transform_point(corner.extend(0.0)).xy());
            for index in 0..corners.len() {
                lines.line(corners[index], corners[(index + 1) % corners.len()], color);
            }
        } else if let Some(ball) = collider.as_ball() {
            let center = transform.translation().xy();
            lines.capsule(center, center, ball.radius(), color);
        } else if let Some(polygon) = collider.as_convex_polygon() {
            let height = if dagger {
                transform.translation().z - world_z::DEBUG_GRID - OVERLAY_LIFT
            } else {
                0.0
            };
            let points: Vec<_> = polygon.points().collect();
            for (&a, &b) in points.iter().zip(points.iter().cycle().skip(1)) {
                let a = transform.transform_point(a.extend(0.0)).xy();
                let b = transform.transform_point(b.extend(0.0)).xy();
                lines.line_at(a, b, color, height);
            }
        }
    }

    if let Some(mut mesh) = meshes.get_mut(&overlay.0) {
        *mesh = lines.into_mesh();
    }
}

fn build_grid(map: &MapResource, current_tile: Option<IVec2>, next_tile: Option<IVec2>) -> Mesh {
    let tools = &colors().tools;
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
            tools.tile_here.color()
        } else if next_tile == Some(tile.pos) {
            tools.tile_next.color()
        } else if !tile.walkable {
            tools.tile_blocked.color()
        } else if matches!(tile.variant, TileVariant::Bridge) {
            tools.tile_bridge.color()
        } else {
            tools.tile.color()
        };

        for index in 0..corners.len() {
            grid.line(corners[index], corners[(index + 1) % corners.len()], color);
        }
        if current_tile == Some(tile.pos) {
            grid.line(corners[0], corners[2], tools.body.color());
            grid.line(corners[1], corners[3], tools.body.color());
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
    fn capsule(&mut self, start: Vec2, end: Vec2, radius: f32, color: Color) {
        use std::f32::consts::{FRAC_PI_2, PI};

        const ARC_STEPS: usize = 12;
        let heading = (end - start).to_angle();
        let points: [Vec2; (ARC_STEPS + 1) * 2] = std::array::from_fn(|index| {
            let (center, angle) = if index <= ARC_STEPS {
                (
                    end,
                    heading - FRAC_PI_2 + PI * index as f32 / ARC_STEPS as f32,
                )
            } else {
                let step = index - ARC_STEPS - 1;
                (
                    start,
                    heading + FRAC_PI_2 + PI * step as f32 / ARC_STEPS as f32,
                )
            };
            center + radius * Vec2::from_angle(angle)
        });
        for index in 0..points.len() {
            self.line(points[index], points[(index + 1) % points.len()], color);
        }
    }

    fn line(&mut self, start: Vec2, end: Vec2, color: Color) {
        self.line_at(start, end, color, 0.0);
    }

    fn line_at(&mut self, start: Vec2, end: Vec2, color: Color, height: f32) {
        let Some(direction) = (end - start).try_normalize() else {
            return;
        };
        let side = direction.perp() * (LINE_WIDTH / 2.0);
        let vertices = [
            start - side,
            end - side,
            end + side,
            start - side,
            end + side,
            start + side,
        ];
        self.positions
            .extend(vertices.map(|point| point.extend(height).to_array()));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f2_enables_and_hides_the_combat_overlay() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<MapResource>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Startup, setup_debug_grid)
            .add_systems(Update, (update_debug_grid, update_combat_debug).chain());
        app.world_mut().spawn((
            Attack,
            Collider::cuboid(12.0, 9.0),
            GlobalTransform::from(Transform::from_xyz(40.0, 50.0, 7.5)),
        ));

        app.update();
        let world = app.world_mut();
        let mut overlay = world.query_filtered::<(&ChildOf, &Mesh3d), With<CombatDebugMesh>>();
        let (parent, mesh) = overlay.single(world).unwrap();
        let (grid, mesh) = (parent.parent(), mesh.0.clone());
        assert_eq!(world.get::<Visibility>(grid), Some(&Visibility::Hidden));

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::F2);
        app.update();
        let world = app.world();
        assert_eq!(world.get::<Visibility>(grid), Some(&Visibility::Inherited));
        let geometry = world.resource::<Assets<Mesh>>().get(&mesh).unwrap();
        assert_eq!(geometry.count_vertices(), 24);

        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(KeyCode::F2);
        keys.press(KeyCode::F2);
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(grid),
            Some(&Visibility::Hidden)
        );
    }
}

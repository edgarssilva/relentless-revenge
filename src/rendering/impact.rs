use bevy::{
    asset::embedded_asset,
    camera::visibility::RenderLayers,
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dPlugin},
};

use super::plugin::{PixelCanvasQuad, PixelWorldCamera, VIEW_WIDTH};
use crate::{
    attack::Lifetime,
    colors::{colors, Colors, Paint},
    GameState,
};

pub(super) struct ImpactPlugin;

impl Plugin for ImpactPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/impact.wesl");
        app.add_plugins(Material2dPlugin::<HitSparks>::default())
            .add_systems(
                PostUpdate,
                draw_impacts
                    .before(super::plugin::snap_camera_and_update_canvas)
                    .before(TransformSystems::Propagate),
            );
    }
}

/// The color of late sparks, then of fresh ones.
pub(crate) type Sparks = fn(&Colors) -> [Paint; 2];

// A separate entity lets sparks survive a killing blow.
#[derive(Component)]
pub(crate) struct Impact {
    target: Option<Entity>,
    origin: Vec3,
    direction: Vec2,
    side_offset: f32,
    tint: Sparks,
    critical: bool,
}

impl Impact {
    pub(crate) fn spawn(
        commands: &mut Commands,
        target: Option<Entity>,
        center: Vec3,
        incoming: Vec2,
        radius: f32,
        tint: Sparks,
        critical: bool,
    ) {
        let side_offset = 0.7 * radius;
        commands.spawn((
            Self {
                target,
                origin: center - incoming.extend(0.0) * side_offset,
                side_offset,
                direction: -incoming,
                tint,
                critical,
            },
            Lifetime(Timer::from_seconds(
                if critical { 0.30 } else { 0.25 },
                TimerMode::Once,
            )),
            DespawnOnExit(GameState::InGame),
        ));
    }
}

#[derive(Asset, AsBindGroup, Clone, Debug, TypePath)]
struct HitSparks {
    #[uniform(0)]
    tint: Vec4,
    #[uniform(0)]
    edge: Vec4,
    #[uniform(0)]
    spray: Vec4,
    #[uniform(0)]
    frame: f32,
}

impl Material2d for HitSparks {
    fn fragment_shader() -> ShaderRef {
        "embedded://isometric/rendering/shaders/impact.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

fn draw_impacts(
    mut commands: Commands,
    camera: Query<(&Transform, &crate::helper::Shake), With<PixelWorldCamera>>,
    canvas: Query<(&Transform, &RenderLayers), With<PixelCanvasQuad>>,
    targets: Query<&Transform, Without<Impact>>,
    mut impacts: Query<
        (
            Entity,
            &mut Impact,
            &Lifetime,
            Option<(&mut Transform, &MeshMaterial2d<HitSparks>)>,
        ),
        (Without<PixelWorldCamera>, Without<PixelCanvasQuad>),
    >,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<HitSparks>>,
    mut quad: Local<Option<Handle<Mesh>>>,
) {
    let (Ok((camera, shake)), Ok((canvas, layers))) = (camera.single(), canvas.single()) else {
        return;
    };
    let scale = canvas.scale.x / VIEW_WIDTH;
    for (entity, mut hit, lifetime, visual) in &mut impacts {
        let frame = (lifetime.0.fraction() * 7.0).floor();
        // Keep the crossing strokes on the hit side through the initial knockback.
        // Once the sparks separate they keep their last world-space origin.
        if frame < 2.0 {
            if let Some(target) = hit.target.and_then(|id| targets.get(id).ok()) {
                let offset = hit.direction * hit.side_offset;
                hit.origin.x = target.translation.x + offset.x;
                hit.origin.y = target.translation.y + offset.y;
            }
        }
        // Project before the camera snaps, using the same shake and crop as the canvas.
        let view = camera.rotation.inverse() * (hit.origin - camera.translation);
        let point = canvas.translation.xy() + (view.xy() - shake.offset()) * scale;
        let pose = Transform::from_translation(point.extend(1.0)).with_scale(Vec3::splat(scale));
        if let Some((mut transform, handle)) = visual {
            *transform = pose;
            if materials.get(&handle.0).is_some_and(|m| m.frame != frame) {
                if let Some(mut material) = materials.get_mut(&handle.0) {
                    material.frame = frame;
                }
            }
            continue;
        }
        let mesh = quad.get_or_insert_with(|| meshes.add(Rectangle::new(21.6, 21.6)));
        let [tint, edge] = (hit.tint)(colors()).map(Paint::linear);
        let outward = (camera.rotation.inverse() * hit.direction.extend(0.0))
            .truncate()
            .normalize_or(Vec2::Y);
        let seed = entity.to_bits() as u32 ^ (entity.to_bits() >> 32) as u32;
        let material = materials.add(HitSparks {
            frame,
            tint: tint.extend(1.0),
            edge: edge.extend(1.0),
            spray: outward
                .extend((seed % 997) as f32)
                .extend(if hit.critical { 7.0 } else { 5.0 }),
        });
        commands.entity(entity).insert((
            Mesh2d(mesh.clone()),
            MeshMaterial2d(material),
            pose,
            layers.clone(),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_strokes_follow_knockback_then_release_the_sparks() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<HitSparks>>()
            .add_systems(Update, draw_impacts);
        let world = app.world_mut();
        world.spawn((
            PixelWorldCamera::default(),
            crate::helper::Shake::default(),
            Transform::default(),
        ));
        world.spawn((
            PixelCanvasQuad,
            RenderLayers::layer(1),
            Transform::from_scale(Vec3::splat(VIEW_WIDTH)),
        ));
        let target = world.spawn(Transform::default()).id();
        Impact::spawn(
            &mut world.commands(),
            Some(target),
            Vec3::Z,
            Vec2::X,
            4.0,
            |c| c.both_blades.third_sparks,
            false,
        );
        world.flush();
        let effect = world
            .query_filtered::<Entity, With<Impact>>()
            .single(world)
            .unwrap();
        app.update();
        let x = |app: &App| app.world().get::<Transform>(effect).unwrap().translation.x;
        let start = x(&app);
        app.world_mut()
            .get_mut::<Transform>(target)
            .unwrap()
            .translation
            .x = 6.0;
        app.update();
        assert_eq!(x(&app), start + 6.0);
        app.world_mut()
            .get_mut::<Lifetime>(effect)
            .unwrap()
            .0
            .tick(std::time::Duration::from_millis(100));
        app.world_mut()
            .get_mut::<Transform>(target)
            .unwrap()
            .translation
            .x = 10.0;
        app.update();
        assert_eq!(x(&app), start + 6.0);
    }

    #[test]
    fn sparks_leave_the_struck_side_for_opposite_hits() {
        let center = Vec3::new(12.0, 7.0, 5.0);
        let mut world = World::new();
        for incoming in [Vec2::X, Vec2::NEG_X] {
            Impact::spawn(
                &mut world.commands(),
                None,
                center,
                incoming,
                4.0,
                |c| c.both_blades.third_sparks,
                false,
            );
        }
        world.flush();
        let mut hits = world.query::<&Impact>();
        let hits = hits.iter(&world).collect::<Vec<_>>();
        let [a, b] = hits.as_slice() else {
            panic!("expected two impacts")
        };
        assert_eq!(a.direction, -b.direction);
        assert!(a.origin.midpoint(b.origin).abs_diff_eq(center, 1e-5));
        for hit in [a, b] {
            assert_eq!(hit.origin.z, center.z);
            assert!((hit.origin - center).xy().dot(hit.direction) > 0.0);
        }
    }
}

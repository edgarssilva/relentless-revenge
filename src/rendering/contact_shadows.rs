use bevy::{
    asset::embedded_asset, camera::visibility::VisibilitySystems,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, BlendState, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef, transform::TransformSystems,
};

use super::{
    pipeline::PixelPostProcessSettings, plugin::snap_visual_children, PixelSnappedVisual,
    KEY_LIGHT_POSITION,
};
use crate::{
    boss::{Boss, SlimeBody},
    enemy::{BodyContact, EnemyKind},
    layers::world_z,
};

pub(super) struct ContactShadowPlugin;

impl Plugin for ContactShadowPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/shadow_decal.wesl");
        app.add_plugins(MaterialPlugin::<ContactInk>::default())
            .add_systems(Startup, prepare_shadows)
            .add_systems(
                PostUpdate,
                (attach_shadows, position_shadows)
                    .chain()
                    .after(snap_visual_children)
                    .before(TransformSystems::Propagate)
                    .before(VisibilitySystems::VisibilityPropagate),
            );
    }
}

#[derive(Asset, AsBindGroup, Clone, Debug, TypePath)]
struct ContactInk {
    #[uniform(0)]
    opacity: Vec2,
}

impl Material for ContactInk {
    fn fragment_shader() -> ShaderRef {
        "embedded://isometric/rendering/shaders/shadow_decal.wesl".into()
    }

    /// Drawn with the world, so water, light and outlines come over it. This phase
    /// follows the solid stones but knows no blending, `specialize` adds that.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Mask(0.0)
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let targets = descriptor.fragment.iter_mut().flat_map(|f| f.targets.iter_mut());
        for target in targets.flatten() {
            target.blend = Some(BlendState::ALPHA_BLENDING);
        }
        if let Some(depth) = &mut descriptor.depth_stencil {
            depth.depth_write_enabled = Some(false);
        }
        Ok(())
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Resource)]
struct ShadowAssets {
    quad: Handle<Mesh>,
    ink: Handle<ContactInk>,
}

fn prepare_shadows(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut inks: ResMut<Assets<ContactInk>>,
) {
    // All decals share geometry and material so Bevy can instance them together.
    commands.insert_resource(ShadowAssets {
        quad: meshes.add(Rectangle::new(2.0, 2.0)),
        ink: inks.add(ContactInk {
            opacity: Vec2::new(0.52, 0.34),
        }),
    });
}

#[derive(Component)]
struct ContactShadow {
    visual: Entity,
}

fn attach_shadows(
    mut commands: Commands,
    assets: Res<ShadowAssets>,
    visuals: Query<(Entity, &ChildOf), Or<(Added<PixelSnappedVisual>, Added<SlimeBody>)>>,
    actors: Query<(), With<BodyContact>>,
) {
    for (visual, owner) in &visuals {
        if actors.contains(owner.parent()) {
            commands.spawn((
                ChildOf(owner.parent()),
                ContactShadow { visual },
                Mesh3d(assets.quad.clone()),
                MeshMaterial3d(assets.ink.clone()),
                Visibility::Hidden,
            ));
        }
    }
}

fn position_shadows(
    settings: Query<&PixelPostProcessSettings>,
    actors: Query<
        (&Transform, &BodyContact, Option<&EnemyKind>, Has<Boss>),
        Without<ContactShadow>,
    >,
    visuals: Query<&Transform, Without<ContactShadow>>,
    mut shadows: Query<(&ChildOf, &ContactShadow, &mut Transform, &mut Visibility)>,
) {
    let enabled = settings
        .single()
        .is_ok_and(|settings| settings.enabled != 0);
    for (owner, shadow, mut pose, mut visibility) in &mut shadows {
        let (Ok((actor, contact, kind, boss)), Ok(visual)) =
            (actors.get(owner.parent()), visuals.get(shadow.visual))
        else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        if !enabled {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        let hover = if matches!(kind, Some(EnemyKind::Eye)) {
            3.0
        } else {
            0.0
        };
        let radius = contact.radius() * if boss { 1.18 } else { 1.0 };
        pose.set_if_neq(shadow_transform(actor, visual, radius, hover));
        visibility.set_if_neq(Visibility::Inherited);
    }
}

fn shadow_transform(actor: &Transform, visual: &Transform, radius: f32, hover: f32) -> Transform {
    // The visual pivot already contains pixel snapping and any knockup or boss leap.
    // Keep the decal under the pivot, without inheriting the model's tilt or heading.
    let origin = actor.transform_point(visual.translation);
    let lift = (origin.z - world_z::MAP + hover).max(0.0);
    let away = -KEY_LIGHT_POSITION.xy().normalize();
    let center = origin.xy() + away * (radius * 0.15 + (lift * 0.20).min(radius * 0.6));
    let local_center = actor
        .compute_affine()
        .inverse()
        .transform_point3(center.extend(world_z::MAP + 0.02));
    let extent = radius * (1.0 - (lift * 0.032).min(0.38));
    Transform {
        translation: local_center,
        rotation: actor.rotation.inverse() * Quat::from_rotation_z(away.to_angle()),
        scale: Vec3::new(extent * 1.1, extent * 0.9, 1.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn airborne_shadows_shrink_and_remain_on_the_floor() {
        let actor =
            Transform::from_xyz(14.0, -3.0, world_z::MAP).with_rotation(Quat::from_rotation_z(1.7));
        let visual = Transform::from_xyz(0.1, -0.2, 0.0);
        let ground = shadow_transform(&actor, &visual, 4.0, 0.0);
        let flying = shadow_transform(&actor, &visual, 4.0, 3.0);
        let jump = shadow_transform(&actor, &Transform::from_xyz(0.1, -0.2, 12.0), 4.0, 0.0);
        assert!(jump.scale.x < flying.scale.x && flying.scale.x < ground.scale.x);
        for pose in [ground, flying, jump] {
            let world = actor.transform_point(pose.translation);
            assert!((world.z - world_z::MAP - 0.02).abs() < 1e-5);
            let cast = world.xy() - actor.transform_point(visual.translation).xy();
            assert!(cast
                .normalize()
                .abs_diff_eq(-KEY_LIGHT_POSITION.xy().normalize(), 1e-5));
        }
    }
}

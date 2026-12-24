//! What creatures drop: jade orbs of experience and gold coins. They are drawn as an
//! effect, so they keep their own colors instead of moving to the closest world color.
use std::f32::consts::TAU;

use bevy::{
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::MeshTag,
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use super::plugin::PixelWorldCamera;
use crate::{game_states::ingame::InGameSet, layers::effect_order, GameState};

/// The drawing reaches this far around the middle, and behind it for the tail.
/// Both count in orb sizes and match pickup_orb.wesl.
const REACH: f32 = 2.;
const TAIL: f32 = 5.;
/// How fast it flies when the tail is at its longest.
const FULL_SPEED: f32 = 90.;

pub(super) fn register(app: &mut App) {
    bevy::asset::embedded_asset!(app, "shaders/pickup_orb.wesl");
    app.add_plugins(MaterialPlugin::<OrbMaterial>::default())
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            face_camera
                .after(InGameSet::Normal)
                .run_if(in_state(GameState::InGame)),
        );
}

#[derive(Asset, AsBindGroup, Clone, TypePath)]
struct OrbMaterial {
    // 1 for a coin.
    #[uniform(0)]
    kind: Vec4,
}

impl Material for OrbMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://isometric/rendering/shaders/pickup_orb.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn depth_bias(&self) -> f32 {
        effect_order::PICKUP
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Resource)]
pub(crate) struct OrbLooks {
    quad: Handle<Mesh>,
    experience: Handle<OrbMaterial>,
    coin: Handle<OrbMaterial>,
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<OrbMaterial>>,
) {
    let mut look = |kind: f32| materials.add(OrbMaterial { kind: Vec4::splat(kind) });
    commands.insert_resource(OrbLooks {
        experience: look(0.),
        coin: look(1.),
        // It turns and flies around the middle of the orb, the tail hangs behind.
        quad: meshes.add(
            Rectangle::new(2. * REACH + TAIL, 2. * REACH)
                .mesh()
                .build()
                .translated_by(Vec3::NEG_X * 0.5 * TAIL),
        ),
    });
}

impl OrbLooks {
    pub(crate) fn dress(&self, coin: bool, size: f32, turn: f32) -> impl Bundle {
        let material = if coin { &self.coin } else { &self.experience };
        (
            Orb {
                size,
                turn,
                flight: Vec3::ZERO,
            },
            Mesh3d(self.quad.clone()),
            MeshMaterial3d(material.clone()),
            MeshTag::new(0),
            NotShadowCaster,
            NotShadowReceiver,
        )
    }
}

#[derive(Component)]
pub(crate) struct Orb {
    size: f32,
    /// Where in its pulse or spin it is, from 0 to 1. So they do not all move as one.
    turn: f32,
    /// Its speed on the way to him.
    pub(crate) flight: Vec3,
}

/// What the shader reads: the length of the tail and the turn, one byte each.
fn tag(tail: f32, turn: f32) -> u32 {
    let byte = |part: f32| (part.clamp(0., 1.) * 255.).round() as u32;
    byte(tail) | (byte(turn) << 8)
}

fn face_camera(
    camera: Query<&Transform, (With<PixelWorldCamera>, Without<Orb>)>,
    mut orbs: Query<(&Orb, &mut Transform, &mut MeshTag)>,
) {
    let Ok(camera) = camera.single() else {
        return;
    };
    for (orb, mut pose, mut look) in &mut orbs {
        let flat = Vec2::new(
            orb.flight.dot(*camera.right()),
            orb.flight.dot(*camera.up()),
        );
        let angle = if flat == Vec2::ZERO { 0. } else { flat.to_angle() };
        pose.rotation = camera.rotation * Quat::from_rotation_z(angle.rem_euclid(TAU));
        pose.scale = Vec3::splat(orb.size);
        look.value = tag(flat.length() / FULL_SPEED, orb.turn);
    }
}

#[cfg(test)]
pub(crate) fn no_looks() -> OrbLooks {
    OrbLooks {
        quad: default(),
        experience: default(),
        coin: default(),
    }
}

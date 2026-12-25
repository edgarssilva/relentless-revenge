//! How it looks when he is only smoke: he turns into a shadow with a torn edge, in
//! `smoke_body.wesl`, and an ink ring on the floor burns down with the time he has left.
use bevy::{
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use super::{pipeline::PixelPostProcessSettings, plugin::PixelWorldCamera};
use crate::{
    controller::{Combo, CHARGE_SECONDS},
    game_states::ingame::InGameSet,
    layers::{effect_order, world_z},
    player::{
        combat::PlayerCombat,
        smoke_form::{shocks, SmokeForm},
        Player,
    },
    stats::{Health, Revenge},
    GameState,
};

/// Half the size of the picture the ring is on.
const REACH: f32 = 13.5;
/// Seconds until he is all smoke, and until the ring is painted.
const TURNS: f32 = 0.08;
const PAINTED: f32 = 0.16;
/// It flickers this long before it is over.
const WARNING: f32 = 0.36;
/// Attack down for less than this is only a tap, and how long the flash of a full charge is.
const TAP: f32 = 0.15;
const FLASH: f32 = 0.14;

pub(super) fn register(app: &mut App) {
    bevy::asset::embedded_asset!(app, "shaders/smoke_ring.wesl");
    app.add_plugins(MaterialPlugin::<Ring>::default())
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            draw.after(InGameSet::Post)
                .run_if(in_state(GameState::InGame)),
        );
}

#[derive(Asset, AsBindGroup, Clone, TypePath)]
struct Ring {
    // How much of it is there, then Revenge.
    #[uniform(0)]
    now: Vec4,
}

impl Material for Ring {
    fn fragment_shader() -> ShaderRef {
        "embedded://isometric/rendering/shaders/smoke_ring.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn depth_bias(&self) -> f32 {
        effect_order::GROUND_RING
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Component)]
struct FloorRing;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut rings: ResMut<Assets<Ring>>,
) {
    commands.spawn((
        FloorRing,
        Mesh3d(meshes.add(Rectangle::new(2., 2.))),
        MeshMaterial3d(rings.add(Ring { now: Vec4::ZERO })),
        Transform::default(),
        Visibility::Hidden,
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
    ));
}

/// How much of him is smoke, zero to one.
fn strength(left: f32) -> f32 {
    if left <= 0. {
        0.
    } else if left < WARNING && (left / 0.06) as i32 % 2 == 0 {
        0.35
    } else {
        ((SmokeForm::SECONDS - left) / TURNS).clamp(0.2, 1.)
    }
}

/// Lightning gathers around him while he charges the flip. It flashes once when it is ready.
/// A tap shows nothing.
fn glow(held: f32) -> f32 {
    let ready = held - CHARGE_SECONDS;
    if ready >= 0. {
        2. - (ready / FLASH).min(1.)
    } else {
        ((held - TAP) / (CHARGE_SECONDS - TAP)).max(0.)
    }
}

type Him<'a> = (
    &'a Transform,
    &'a SmokeForm,
    &'a Health,
    &'a PlayerCombat,
    &'a Revenge,
    &'a Combo,
);

fn draw(
    time: Res<Time>,
    player: Query<Him, With<Player>>,
    mut camera: Query<&mut PixelPostProcessSettings, With<PixelWorldCamera>>,
    mut ring: Query<
        (&mut Transform, &mut Visibility, &MeshMaterial3d<Ring>),
        (With<FloorRing>, Without<Player>),
    >,
    mut rings: ResMut<Assets<Ring>>,
) {
    let (Ok(mut style), Ok((mut pose, mut shown, material))) =
        (camera.single_mut(), ring.single_mut())
    else {
        return;
    };
    let Ok((him, form, health, build, rage, combo)) = player.single() else {
        style.smoke_feet = Vec4::ZERO;
        style.smoke_now = Vec4::ZERO;
        shown.set_if_neq(Visibility::Hidden);
        return;
    };
    let feet = him.translation + Vec3::Z * (world_z::MAP - world_z::PLAYER);
    // In a dash he is smoke too, for as long as nothing can hurt him.
    let smoke = if form.on() {
        strength(form.left())
    } else {
        f32::from(u8::from(health.safe))
    };
    style.smoke_feet = feet.extend(smoke);
    style.smoke_now = Vec4::new(
        (time.elapsed_secs_wrapped() * 12.).floor() / 12.,
        f32::from(u8::from(rage.active)),
        f32::from(u8::from(form.on() && shocks(build, rage))),
        if build.has_finisher() {
            glow(combo.charge() * CHARGE_SECONDS)
        } else {
            0.
        },
    );
    if !form.on() {
        shown.set_if_neq(Visibility::Hidden);
        return;
    }
    shown.set_if_neq(Visibility::Visible);
    *pose = Transform::from_translation(feet + Vec3::Z * (world_z::GROUND_MARK - world_z::MAP))
        .with_scale(Vec3::new(REACH, REACH, 1.));
    if let Some(mut material) = rings.get_mut(&material.0) {
        let there = ((SmokeForm::SECONDS - form.left()) / PAINTED).min(form.left() / SmokeForm::SECONDS);
        material.now = Vec4::new(there, style.smoke_now.y, 0., 0.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tap_shows_nothing_and_a_full_charge_flashes_once() {
        assert_eq!((glow(0.), glow(TAP)), (0., 0.));
        assert!(glow(0.3) > 0. && glow(0.3) < 1.);
        assert_eq!((glow(CHARGE_SECONDS), glow(9.)), (2., 1.));
    }

    #[test]
    fn he_turns_fast_and_flickers_before_it_is_over() {
        assert_eq!(strength(0.), 0.);
        assert!(strength(SmokeForm::SECONDS - TURNS) > 0.999);
        assert_eq!(strength(0.7), 1.);
        let last: Vec<f32> = (1..36).map(|n| strength(n as f32 / 100.)).collect();
        assert!(last.contains(&0.35) && last.contains(&1.));
    }
}

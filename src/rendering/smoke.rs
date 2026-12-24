//! The black and red smoke he leaves behind when he dashes, one dry brush stroke
//! from where he stood to where he is. Violet in Revenge.
use bevy::{
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use super::plugin::PixelWorldCamera;
use crate::{
    game_states::ingame::InGameSet, layers::{effect_order, world_z}, player::Player, state::State, stats::Revenge,
    GameState,
};

/// Seconds until the last of it is gone, after he arrives.
const FADE: f32 = 0.30;
const WIDTH: f32 = 8.;
/// How far behind him it hangs, seen from the camera.
const BEHIND: f32 = 4.;
/// Runs a little past both ends, where the stroke is thin.
const OVERSHOOT: f32 = 4.5;
/// The middle of his body above the floor.
const HEIGHT: f32 = 6.;
/// Closer than one floor is a dash, further is a new floor.
const LONGEST: f32 = 120.;

pub(super) fn register(app: &mut App) {
    bevy::asset::embedded_asset!(app, "shaders/streak.wesl");
    app.add_plugins(MaterialPlugin::<Smoke>::default())
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            follow_dash
                .after(InGameSet::Post)
                .run_if(in_state(GameState::InGame)),
        );
}

#[derive(Asset, AsBindGroup, Clone, TypePath)]
struct Smoke {
    // Length over width, how far it faded, Revenge, seed.
    #[uniform(0)]
    stroke: Vec4,
}

impl Material for Smoke {
    fn fragment_shader() -> ShaderRef {
        "embedded://isometric/rendering/shaders/streak.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn depth_bias(&self) -> f32 {
        effect_order::DASH_SMOKE
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Component)]
struct DashSmoke;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Smoke>>,
) {
    commands.spawn((
        DashSmoke,
        Mesh3d(meshes.add(Rectangle::new(1., 1.))),
        MeshMaterial3d(materials.add(Smoke { stroke: Vec4::ZERO })),
        Transform::default(),
        Visibility::Hidden,
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
    ));
}

/// Where the dash began and ended, and how long ago that was.
#[derive(Default)]
struct Trail {
    from: Vec3,
    to: Vec3,
    age: f32,
    dashing: bool,
}

impl Trail {
    /// How much of the smoke faded, or none when there is nothing to draw.
    fn follow(&mut self, at: Vec3, dashing: bool, dt: f32) -> Option<f32> {
        match (dashing, self.dashing) {
            // He may have moved since the last frame, so start where he was then.
            (true, false) => (self.from, self.age) = (self.to, 0.),
            (false, _) => self.age += dt,
            _ => {}
        }
        if dashing || self.dashing || self.age >= FADE {
            self.to = at;
        }
        self.dashing = dashing;
        let long = self.from.distance(self.to);
        (self.age < FADE && (2. ..LONGEST).contains(&long)).then_some(self.age / FADE)
    }
}

fn follow_dash(
    time: Res<Time>,
    player: Query<(&Transform, &State, &Revenge), With<Player>>,
    camera: Query<&Transform, (With<PixelWorldCamera>, Without<Player>, Without<DashSmoke>)>,
    mut smoke: Query<
        (&mut Transform, &mut Visibility, &MeshMaterial3d<Smoke>),
        (With<DashSmoke>, Without<Player>),
    >,
    mut materials: ResMut<Assets<Smoke>>,
    mut trail: Local<Option<Trail>>,
) {
    let (Ok(camera), Ok((mut pose, mut shown, material))) = (camera.single(), smoke.single_mut())
    else {
        return;
    };
    let faded = player.single().ok().and_then(|(at, state, _)| {
        let at = at.translation;
        trail
            .get_or_insert_with(|| Trail {
                from: at,
                to: at,
                age: FADE,
                dashing: false,
            })
            .follow(at, state.equals(State::Dashing), time.delta_secs())
    });
    if player.is_empty() {
        *trail = None;
    }
    let (Some(faded), Some(trail)) = (faded, trail.as_ref()) else {
        shown.set_if_neq(Visibility::Hidden);
        return;
    };
    shown.set_if_neq(Visibility::Visible);
    let span = trail.to - trail.from;
    let flat = Vec2::new(span.dot(*camera.right()), span.dot(*camera.up()));
    let long = flat.length() + 2. * OVERSHOOT;
    let floor = Vec3::Z * (world_z::MAP - world_z::PLAYER + HEIGHT);
    *pose = Transform {
        translation: trail.from.midpoint(trail.to) + floor + camera.forward() * BEHIND,
        rotation: camera.rotation * Quat::from_rotation_z(flat.to_angle()),
        scale: Vec3::new(long, WIDTH, 1.),
    };
    let revenge = player.single().is_ok_and(|(_, _, rage)| rage.active);
    if let Some(mut material) = materials.get_mut(&material.0) {
        material.stroke = Vec4::new(long / WIDTH, faded, revenge as u8 as f32, trail.from.x);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_spans_the_dash_then_fades_and_ignores_a_new_floor() {
        let start = Vec3::X * 5.;
        let mut trail = Trail {
            from: start,
            to: start,
            age: FADE,
            dashing: false,
        };
        assert_eq!(trail.follow(Vec3::X * 6., false, 0.1), None);
        assert_eq!(trail.follow(Vec3::X * 16., true, 0.1), Some(0.));
        assert_eq!(trail.from, Vec3::X * 6.);
        trail.follow(Vec3::X * 30., true, 0.1);
        // It stays where he landed while he walks on.
        let faded = trail.follow(Vec3::X * 31., false, 0.1).unwrap();
        assert!(faded > 0. && faded < 1.);
        trail.follow(Vec3::X * 50., false, 0.1);
        assert_eq!(trail.to, Vec3::X * 31.);
        assert_eq!(trail.follow(Vec3::X * 60., false, 1.), None);
        assert_eq!(trail.follow(Vec3::X * 900., true, 0.1), None);
    }
}

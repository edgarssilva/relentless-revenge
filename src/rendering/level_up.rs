//! A new level: two jade ribbons wind into him and light runs up his body, which
//! `level_light.wesl` draws. When the level also heals him, a small wave of light runs out.
use bevy::{
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use super::{pipeline::PixelPostProcessSettings, plugin::PixelWorldCamera};
use crate::{
    floor::GenerateFloorMessage,
    game_states::ingame::InGameSet,
    layers::{effect_order, world_z},
    player::{HeroAsset, Player, PlayerLevelUp},
    progression::LevelHealing,
    GameState,
};

/// The ribbons are inside him after this many seconds. Then the light and the wave start.
const GATHER: f32 = 0.62;
const RIBBONS: f32 = 1.05;
const LIGHT: f32 = 0.67;
const WAVE: f32 = 0.7;

/// How far the wave runs, and half the size of the picture the ribbons are on.
/// Both match level_wave.wesl and level_ribbons.wesl.
const REACH: f32 = 26.;
const FRAME: Vec2 = Vec2::new(14., 22.);
/// The picture hangs this far under his feet, because the circle around him does too.
const BELOW: f32 = 6.;
/// The two halves of the ribbons stand this far in front of him and behind him.
const APART: f32 = 7.;

pub(super) fn register(app: &mut App) {
    bevy::asset::embedded_asset!(app, "shaders/level_ribbons.wesl");
    bevy::asset::embedded_asset!(app, "shaders/level_wave.wesl");
    app.init_resource::<Rise>()
        .add_plugins((
            MaterialPlugin::<Ribbons>::default(),
            MaterialPlugin::<Wave>::default(),
        ))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (advance, draw)
                .chain()
                .after(InGameSet::Post)
                .run_if(in_state(GameState::InGame)),
        )
        .add_systems(PostUpdate, light_him.after(TransformSystems::Propagate));
}

/// The level he is gaining right now.
#[derive(Resource, Default)]
struct Rise(Option<Moment>);

struct Moment {
    age: f32,
    heals: bool,
    /// The wave stays where he stood when it started.
    burst: Option<Vec3>,
}

impl Moment {
    fn ribbons(&self) -> Option<f32> {
        part(self.age, RIBBONS)
    }

    fn light(&self) -> Option<f32> {
        part(self.age - GATHER, LIGHT)
    }

    fn wave(&self) -> Option<f32> {
        part(self.age - GATHER, WAVE)
    }
}

/// How far along something is, from 0 to 1, while it lasts.
fn part(age: f32, long: f32) -> Option<f32> {
    (0. ..long).contains(&age).then_some(age / long)
}

#[derive(Asset, AsBindGroup, Clone, TypePath)]
struct Ribbons {
    // How far along, then 1 for the half in front of him and -1 for the half behind.
    #[uniform(0)]
    now: Vec4,
}

#[derive(Asset, AsBindGroup, Clone, TypePath)]
struct Wave {
    // How far along.
    #[uniform(0)]
    now: Vec4,
}

macro_rules! see_through {
    ($Kind:ty, $file:literal, $order:expr) => {
        impl Material for $Kind {
            fn fragment_shader() -> ShaderRef {
                concat!("embedded://isometric/rendering/shaders/", $file).into()
            }
            fn alpha_mode(&self) -> AlphaMode {
                AlphaMode::Blend
            }
            fn depth_bias(&self) -> f32 {
                $order
            }
            fn enable_prepass() -> bool {
                false
            }
            fn enable_shadows() -> bool {
                false
            }
        }
    };
}
see_through!(Ribbons, "level_ribbons.wesl", effect_order::LEVEL_RIBBONS);
see_through!(Wave, "level_wave.wesl", effect_order::GROUND_RING);

/// Half of the ribbons: 1 in front of him, -1 behind him.
#[derive(Component)]
struct Half(f32);

#[derive(Component)]
struct GroundWave;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut ribbons: ResMut<Assets<Ribbons>>,
    mut waves: ResMut<Assets<Wave>>,
) {
    let quad = meshes.add(Rectangle::new(2., 2.));
    let hidden = || {
        (
            Mesh3d(quad.clone()),
            Transform::default(),
            Visibility::Hidden,
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
        )
    };
    for side in [1., -1.] {
        let now = Vec4::new(0., side, 0., 0.);
        commands.spawn((
            Half(side),
            MeshMaterial3d(ribbons.add(Ribbons { now })),
            hidden(),
        ));
    }
    let now = Vec4::ZERO;
    commands.spawn((
        GroundWave,
        MeshMaterial3d(waves.add(Wave { now })),
        hidden(),
    ));
}

fn feet(player: &Transform) -> Vec3 {
    player.translation + Vec3::Z * (world_z::MAP - world_z::PLAYER)
}

fn advance(
    time: Res<Time>,
    mut levels: MessageReader<PlayerLevelUp>,
    mut floors: MessageReader<GenerateFloorMessage>,
    player: Query<&Transform, With<Player>>,
    mut rise: ResMut<Rise>,
) {
    if let Some(now) = &mut rise.0 {
        now.age += time.delta_secs();
    }
    if let Some(level) = levels.read().last() {
        rise.0 = Some(Moment {
            age: 0.,
            heals: level.healing != LevelHealing::Locked,
            burst: None,
        });
    }
    let new_floor = floors.read().last().is_some();
    let Ok(player) = player.single() else {
        rise.0 = None;
        return;
    };
    let over = |now: &Moment| now.age >= GATHER + LIGHT.max(WAVE);
    if new_floor || rise.0.as_ref().is_some_and(over) {
        rise.0 = None;
    }
    if let Some(now) = &mut rise.0 {
        if now.heals && now.burst.is_none() && now.age >= GATHER {
            now.burst = Some(feet(player));
        }
    }
}

type Drawn<'a, Kind> = (
    &'a mut Transform,
    &'a mut Visibility,
    &'a MeshMaterial3d<Kind>,
);

fn draw(
    rise: Res<Rise>,
    player: Query<&Transform, With<Player>>,
    camera: Query<&Transform, (With<PixelWorldCamera>, Without<Player>)>,
    mut halves: Query<
        (&Half, Drawn<Ribbons>),
        (
            Without<GroundWave>,
            Without<Player>,
            Without<PixelWorldCamera>,
        ),
    >,
    mut wave: Query<Drawn<Wave>, (With<GroundWave>, Without<Player>, Without<PixelWorldCamera>)>,
    mut ribbons: ResMut<Assets<Ribbons>>,
    mut waves: ResMut<Assets<Wave>>,
) {
    let now = rise.0.as_ref();
    let winding = now.and_then(Moment::ribbons).zip(player.single().ok());
    for (&Half(side), (mut pose, mut shown, material)) in &mut halves {
        let (Some((along, player)), Ok(camera)) = (winding, camera.single()) else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        shown.set_if_neq(Visibility::Visible);
        *pose = Transform {
            translation: feet(player)
                + camera.up() * (FRAME.y - BELOW)
                + camera.back() * (APART * side),
            rotation: camera.rotation,
            scale: FRAME.extend(1.),
        };
        if let Some(mut material) = ribbons.get_mut(&material.0) {
            material.now.x = along;
        }
    }
    let Ok((mut pose, mut shown, material)) = wave.single_mut() else {
        return;
    };
    let Some((along, at)) = now.and_then(|now| now.wave().zip(now.burst)) else {
        shown.set_if_neq(Visibility::Hidden);
        return;
    };
    shown.set_if_neq(Visibility::Visible);
    *pose = Transform::from_translation(at + Vec3::Z * world_z::GROUND_MARK)
        .with_scale(Vec3::new(REACH, REACH, 1.));
    if let Some(mut material) = waves.get_mut(&material.0) {
        material.now.x = along;
    }
}

fn light_him(
    rise: Res<Rise>,
    hero: Query<&GlobalTransform, With<HeroAsset>>,
    mut style: Query<&mut PixelPostProcessSettings, With<PixelWorldCamera>>,
) {
    let Ok(mut style) = style.single_mut() else {
        return;
    };
    let along = rise.0.as_ref().and_then(Moment::light);
    // One means it is over, so there is nothing to light.
    style.level_light = match (along, hero.single()) {
        (Some(along), Ok(hero)) => hero.translation().extend(along),
        _ => Vec4::W,
    };
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn the_wave_only_comes_with_healing_and_waits_for_the_ribbons() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Rise>()
            .add_message::<PlayerLevelUp>()
            .add_message::<GenerateFloorMessage>()
            .add_systems(Update, advance);
        let player = app.world_mut().spawn((Player, Transform::default())).id();
        let level_up = |app: &mut App, healing| {
            app.world_mut().write_message(PlayerLevelUp {
                level: 2,
                learned: None,
                healing,
            });
            app.update();
        };
        let wait = |app: &mut App, seconds: f32| {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_secs_f32(seconds));
            app.update();
        };
        let burst = |app: &App| app.world().resource::<Rise>().0.as_ref().unwrap().burst;

        level_up(&mut app, LevelHealing::Locked);
        wait(&mut app, GATHER * 1.1);
        assert_eq!(burst(&app), None);

        level_up(&mut app, LevelHealing::New);
        wait(&mut app, GATHER * 0.5);
        assert_eq!(burst(&app), None);

        // He walks on while the ribbons wind in. The wave starts where he is then.
        let there = Vec3::new(20., 5., 0.);
        app.world_mut()
            .get_mut::<Transform>(player)
            .unwrap()
            .translation = there;
        wait(&mut app, GATHER * 0.6);
        assert_eq!(burst(&app).unwrap().truncate(), there.truncate());
        wait(&mut app, LIGHT.max(WAVE));
        assert!(app.world().resource::<Rise>().0.is_none());

        // A new floor takes it away.
        level_up(&mut app, LevelHealing::Known);
        app.world_mut()
            .write_message(GenerateFloorMessage { seed: 1 });
        app.update();
        assert!(app.world().resource::<Rise>().0.is_none());
    }
}

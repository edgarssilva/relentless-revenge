//! What a hit and Revenge do outside the HUD: the border around the world, a
//! blink where time stops, a kick of the camera and a flash on him.
use bevy::prelude::*;

use super::{
    actor_material,
    canvas::PixelCanvas,
    hud::{ease, NEAR_REVENGE},
    plugin::{PixelCanvasQuad, PixelWorldCamera},
    ActorOutline, ToonMaterial, ToonRamp,
};
use crate::{
    game_states::ingame::InGameSet,
    helper::Shake,
    player::{Player, PlayerHit},
    stats::Revenge,
    GameState,
};

/// How far the border reaches into the 640 x 360 picture, in pixels.
const REACH: f32 = 46.;
/// A crowd keeps the red lit instead of making it flicker.
const RELIGHT: f32 = 0.4;
const HIT_STOP: f32 = 0.07;
const REVENGE_STOP: f32 = 0.12;
/// Never two stops in a row, or a crowd would freeze the game.
const STOP_REST: f32 = 0.5;
const STOP_SPEED: f32 = 0.04;
/// He is white for the first part, then red.
const FLASH: f32 = 0.28;

pub(super) fn register(app: &mut App) {
    app.init_resource::<Flash>()
        .add_systems(Startup, prepare_flash)
        .add_systems(
            Update,
            (react, flash_player)
                .chain()
                .after(InGameSet::Post)
                .run_if(in_state(GameState::InGame)),
        );
}

/// The material a part of him wears when nothing hits him.
#[derive(Component)]
pub(crate) struct Skin(pub Handle<ToonMaterial>);

/// How much is left of the last hit on him, one to zero.
#[derive(Resource, Default)]
pub(super) struct Flash(f32);

impl Flash {
    /// White first, then red.
    pub fn tone(&self) -> Option<ToonRamp> {
        match self.0 {
            left if left > 0.6 => Some(ToonRamp::Ivory),
            left if left > 0. => Some(ToonRamp::Crimson),
            _ => None,
        }
    }
}

#[derive(Resource)]
struct FlashMaterials {
    white: Handle<ToonMaterial>,
    red: Handle<ToonMaterial>,
}

fn prepare_flash(mut commands: Commands, mut materials: ResMut<Assets<ToonMaterial>>) {
    let mut paint = |ramp| materials.add(actor_material(ramp, ActorOutline::Player));
    commands.insert_resource(FlashMaterials {
        white: paint(ToonRamp::Ivory),
        red: paint(ToonRamp::Crimson),
    });
}

fn flash_player(
    flash: Res<Flash>,
    materials: Res<FlashMaterials>,
    mut parts: Query<(&Skin, &mut MeshMaterial3d<ToonMaterial>)>,
) {
    for (skin, mut current) in &mut parts {
        let desired = match flash.tone() {
            Some(ToonRamp::Ivory) => &materials.white,
            Some(_) => &materials.red,
            None => &skin.0,
        };
        if &current.0 != desired {
            current.0 = desired.clone();
        }
    }
}

struct Border {
    blood: f32,
    frost: f32,
    relight: f32,
    revenge: bool,
    /// The bar as the mist sees it. See `PixelCanvas::bars`.
    ends: Vec2,
}

impl Default for Border {
    fn default() -> Self {
        Self {
            blood: 0.,
            frost: 0.,
            relight: 0.,
            revenge: false,
            ends: Vec2::Y,
        }
    }
}

#[derive(Default)]
struct Stop {
    left: f32,
    rest: f32,
    /// The speed to go back to.
    speed: f32,
}

fn react(
    real: Res<Time<Real>>,
    mut clock: ResMut<Time<Virtual>>,
    mut hits: MessageReader<PlayerHit>,
    mut flash: ResMut<Flash>,
    player: Query<&Revenge, With<Player>>,
    mut camera: Query<&mut Shake, With<PixelWorldCamera>>,
    canvas: Query<&MeshMaterial2d<PixelCanvas>, With<PixelCanvasQuad>>,
    mut canvases: ResMut<Assets<PixelCanvas>>,
    mut border: Local<Border>,
    mut stop: Local<Stop>,
) {
    let lost = hits
        .read()
        .fold(0_u32, |lost, hit| lost.saturating_add(hit.0));
    let hit = lost > 0;
    let rage = player.single().ok();
    let revenge = rage.is_some_and(|rage| rage.active);
    let burst = revenge && !border.revenge;
    border.revenge = revenge;

    // The results screen stops the clock. Without him the border must still fade.
    let dt = if rage.is_some() {
        clock.delta_secs()
    } else {
        real.delta_secs()
    };
    flash.0 = (flash.0 - dt / FLASH).max(0.);
    border.relight -= real.delta_secs();
    border.blood = (border.blood - dt).max(0.);
    if hit {
        if border.relight <= 0. {
            border.relight = RELIGHT;
            border.blood = 1.;
        }
        border.blood = border.blood.max(0.8);
        flash.0 = if revenge { 0.75 } else { 1. };
        if let Ok(mut shake) = camera.single_mut() {
            shake.add_damage(60 + lost.min(60), 6);
        }
    }
    // It creeps in just before Revenge, bursts when it starts, then stays lower.
    let goal = rage.map_or(0., |rage| {
        if rage.active {
            0.62
        } else {
            let full = rage.amount / rage.total.max(1.);
            0.32 * ((full - NEAR_REVENGE) / (1. - NEAR_REVENGE)).clamp(0., 1.)
        }
    });
    if burst {
        (border.frost, border.blood, flash.0) = (1.25, 0., 0.);
    }
    let speed = if border.frost > goal { 3.2 } else { 6. };
    border.frost += (goal - border.frost) * ease(speed, dt);
    if border.frost < 0.01 {
        border.frost = 0.;
    }

    let ends = rage.map_or(Vec2::Y, |rage| {
        if rage.active {
            let (from, to) = rage.span(rage.amount / rage.total.max(1.));
            Vec2::new(from, to)
        } else {
            let sides = rage.sides();
            Vec2::new(sides.x, 1. - sides.y)
        }
    });
    let speed = if revenge { f32::MAX } else { 12. };
    border.ends = border.ends.lerp(ends, ease(speed, dt));

    let hurt = (border.blood * 1.2).min(1.).powf(1.5);
    let look = Vec4::new(hurt, border.frost, real.elapsed_secs(), REACH);
    let bars = border.ends.extend(revenge as u8 as f32);
    if let Ok(canvas) = canvas.single() {
        // Left alone while nothing shows, so the material is not uploaded every frame.
        let smoking = revenge || bars.x > 0.001 || bars.y < 0.999;
        let stale = |canvas: &PixelCanvas| {
            canvas.border.xy() != look.xy()
                || canvas.bars.z != bars.z
                || look.x + look.y > 0.
                || smoking
        };
        if canvases.get(&canvas.0).is_some_and(stale) {
            if let Some(mut canvas) = canvases.get_mut(&canvas.0) {
                (canvas.border, canvas.bars) = (look, bars);
            }
        }
    }

    stop.rest -= real.delta_secs();
    if stop.left > 0. {
        stop.left -= real.delta_secs();
        if stop.left <= 0. {
            clock.set_relative_speed(stop.speed);
        }
    }
    let wanted = burst || hit && stop.rest <= 0.;
    if wanted && rage.is_some() && stop.left <= 0. && !clock.is_paused() {
        stop.speed = clock.relative_speed();
        stop.left = if burst { REVENGE_STOP } else { HIT_STOP };
        stop.rest = STOP_REST;
        clock.set_relative_speed(stop.speed * STOP_SPEED);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn stage() -> (App, Entity, Handle<PixelCanvas>) {
        let mut app = App::new();
        app.init_resource::<Assets<PixelCanvas>>()
            .init_resource::<Time<Real>>()
            .init_resource::<Time<Virtual>>()
            .init_resource::<Flash>()
            .add_message::<PlayerHit>()
            .add_systems(Update, react);
        let canvas = app
            .world_mut()
            .resource_mut::<Assets<PixelCanvas>>()
            .add(PixelCanvas {
                crop: Vec3::ZERO,
                border: Vec4::ZERO,
                bars: Vec3::Y,
                menu: Vec2::ZERO,
                image: default(),
            });
        app.world_mut()
            .spawn((PixelCanvasQuad, MeshMaterial2d(canvas.clone())));
        let player = app.world_mut().spawn((Player, Revenge::default())).id();
        tick(&mut app, 0.);
        (app, player, canvas)
    }

    fn tick(app: &mut App, secs: f32) {
        let step = Duration::from_secs_f32(secs);
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(step);
        let mut clock = app.world_mut().resource_mut::<Time<Virtual>>();
        let scaled = if clock.is_paused() {
            Duration::ZERO
        } else {
            step.mul_f32(clock.relative_speed())
        };
        clock.advance_by(scaled);
        app.update();
    }

    fn border(app: &App, canvas: &Handle<PixelCanvas>) -> Vec4 {
        let canvases = app.world().resource::<Assets<PixelCanvas>>();
        canvases.get(canvas).unwrap().border
    }

    fn speed(app: &App) -> f32 {
        app.world().resource::<Time<Virtual>>().relative_speed()
    }

    #[test]
    fn a_hit_lights_the_border_stops_time_and_gives_the_speed_back() {
        let (mut app, _, canvas) = stage();
        app.world_mut()
            .resource_mut::<Time<Virtual>>()
            .set_relative_speed(0.5);
        app.world_mut().write_message(PlayerHit(7));
        tick(&mut app, 0.016);
        assert_eq!(border(&app, &canvas).x, 1.);
        assert!(speed(&app) < 0.1);
        tick(&mut app, 0.08);
        assert_eq!(speed(&app), 0.5);
        // A crowd can not freeze the game.
        app.world_mut().write_message(PlayerHit(7));
        tick(&mut app, 0.016);
        assert_eq!(speed(&app), 0.5);
        tick(&mut app, 3.);
        assert_eq!(border(&app, &canvas).x, 0.);
    }

    #[test]
    fn frost_creeps_in_before_revenge_and_stays_until_it_ends() {
        let (mut app, player, canvas) = stage();
        let mut set = |amount: f32, active: bool, secs: f32| {
            let mut rage = app.world_mut().get_mut::<Revenge>(player).unwrap();
            (rage.amount, rage.active) = (rage.total * amount, active);
            tick(&mut app, secs);
            border(&app, &canvas).y
        };
        assert_eq!(set(0.8, false, 0.1), 0.);
        let near = set(0.99, false, 1.);
        assert!(near > 0.2 && near < 0.4);
        assert!(set(1., true, 0.016) > 1.);
        set(0.9, true, 0.2);
        assert!((set(0.5, true, 5.) - 0.62).abs() < 0.01);
        assert_eq!(set(0., false, 5.), 0.);
    }

    #[test]
    fn the_mist_follows_both_sides_of_the_bar_and_then_the_purple() {
        let (mut app, player, canvas) = stage();
        let mut set = |amount: f32, red: f32, active: bool| {
            let mut rage = app.world_mut().get_mut::<Revenge>(player).unwrap();
            (rage.amount, rage.red) = (rage.total * amount, rage.total * red);
            (rage.active, rage.meet) = (active, 0.6);
            tick(&mut app, 2.);
            let canvases = app.world().resource::<Assets<PixelCanvas>>();
            canvases.get(&canvas).unwrap().bars
        };
        assert!(set(0.5, 0.3, false).abs_diff_eq(Vec3::new(0.3, 0.8, 0.), 0.01));
        assert!(set(1., 0.6, true).abs_diff_eq(Vec3::new(0., 1., 1.), 0.01));
        assert!(set(0.5, 0.3, true).abs_diff_eq(Vec3::new(0.3, 0.8, 1.), 0.01));
        assert!(set(0., 0., false).abs_diff_eq(Vec3::Y, 0.01));
    }

    #[test]
    fn a_killing_blow_fades_while_the_results_pause_the_clock() {
        let (mut app, player, canvas) = stage();
        app.world_mut().write_message(PlayerHit(7));
        app.world_mut().despawn(player);
        app.world_mut().resource_mut::<Time<Virtual>>().pause();
        tick(&mut app, 0.016);
        assert_eq!(border(&app, &canvas).x, 1.);
        assert_eq!(speed(&app), 1.);
        tick(&mut app, 2.);
        assert_eq!(border(&app, &canvas).x, 0.);
    }
}

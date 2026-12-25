//! Keeps the game fast on a phone, and measures where the time of a frame goes.
//! `RR_SPEED=1` on a PC writes the same numbers to the log.
use std::{
    sync::atomic::{AtomicU64, Ordering::Relaxed},
    time::Instant,
};

use bevy::{
    ecs::schedule::{Schedules, SingleThreadedExecutor},
    prelude::*,
    render::{
        settings::{RenderCreation, WgpuLimits, WgpuSettings},
        view::window::prepare_windows,
        Render, RenderApp, RenderPlugin, RenderSystems,
    },
};

/// Microseconds since the last report.
static GAME: AtomicU64 = AtomicU64::new(0);
static DRAW: AtomicU64 = AtomicU64::new(0);
static WAIT: AtomicU64 = AtomicU64::new(0);

/// How long one frame took on average, in milliseconds.
#[derive(Resource, Clone, Copy, Default)]
pub(crate) struct Speed {
    pub frames: f32,
    /// The rules of the game.
    pub game: f32,
    /// Telling the graphics chip what to draw.
    pub draw: f32,
    /// Waiting for the graphics chip or the screen.
    pub wait: f32,
}

#[derive(Resource)]
struct Began(Instant);

/// Only the render world has this.
#[derive(Resource)]
struct Asked(Instant);

fn add(to: &AtomicU64, since: Instant) {
    to.fetch_add(since.elapsed().as_micros() as u64, Relaxed);
}

fn report(time: Res<Time<Real>>, mut since: Local<(f32, u32)>, mut speed: ResMut<Speed>) {
    let (seconds, frames) = &mut *since;
    *seconds += time.delta_secs();
    *frames += 1;
    if *seconds < 0.5 {
        return;
    }
    let count = *frames as f32;
    let each = |sum: &AtomicU64| sum.swap(0, Relaxed) as f32 / 1000. / count;
    let wait = each(&WAIT);
    *speed = Speed {
        frames: count / *seconds,
        game: each(&GAME),
        draw: (each(&DRAW) - wait).max(0.),
        wait,
    };
    *since = default();
}

pub(crate) struct SpeedPlugin;

impl Plugin for SpeedPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Speed>()
            .insert_resource(Began(Instant::now()))
            .add_systems(First, (|mut began: ResMut<Began>| began.0 = Instant::now()).before(report))
            .add_systems(First, report)
            .add_systems(Last, |began: Res<Began>| add(&GAME, began.0));
        if std::env::var_os("RR_SPEED").is_some() {
            app.add_systems(Update, |speed: Res<Speed>| {
                if speed.is_changed() {
                    let Speed { frames, game, draw, wait } = *speed;
                    info!("SPEED {frames:.0} fps, game {game:.2}, draw {draw:.2}, wait {wait:.2}");
                }
            });
        }
        let Some(render) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render
            .insert_resource(Began(Instant::now()))
            .insert_resource(Asked(Instant::now()))
            .add_systems(
                Render,
                (
                    (|mut began: ResMut<Began>| began.0 = Instant::now())
                        .before(RenderSystems::ExtractCommands),
                    (|mut asked: ResMut<Asked>| asked.0 = Instant::now()).before(prepare_windows),
                    (|asked: Res<Asked>| add(&WAIT, asked.0)).after(prepare_windows),
                    (|began: Res<Began>| add(&DRAW, began.0)).after(RenderSystems::PostCleanup),
                ),
            );
    }
}

/// Bevy can let the graphics chip decide what is hidden and what gets drawn. That pays off with
/// thousands of things. Here it only adds steps a phone has to wait for. These limits choose the
/// simple way (Bevy does the same on a Pixel 10), and leave out the parts of Bevy that this game
/// never uses. The limits of WebGL 2 would leave out even more, but his cape needs more than that.
pub(crate) fn render_plugin() -> RenderPlugin {
    RenderPlugin {
        render_creation: RenderCreation::Automatic(Box::new(WgpuSettings {
            constrained_limits: Some(WgpuLimits {
                max_compute_workgroup_storage_size: 0,
                max_storage_textures_per_shader_stage: 0,
                ..WgpuLimits::unlimited()
            }),
            ..default()
        })),
        ..default()
    }
}

/// The systems of this game are small. Spreading them over eight cores costs more in waking the
/// cores than it saves, and on a phone half of the cores are slow. The game and the drawing
/// still run next to each other. Call this after all plugins.
pub(crate) fn one_core_each(app: &mut App) {
    let render = app.get_sub_app_mut(RenderApp).map(|app| app.world_mut());
    if let Some(mut schedules) = render.and_then(|world| world.get_resource_mut::<Schedules>()) {
        for (_, schedule) in schedules.iter_mut() {
            schedule.set_executor(SingleThreadedExecutor::new());
        }
    }
    for (_, schedule) in app.world_mut().resource_mut::<Schedules>().iter_mut() {
        schedule.set_executor(SingleThreadedExecutor::new());
    }
}

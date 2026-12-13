use crate::{movement::direction::Direction, state::State, GameState};
use bevy::{
    asset::Handle,
    ecs::schedule::IntoScheduleConfigs,
    input::InputSystems,
    platform::collections::HashMap,
    prelude::{
        in_state, App, ButtonInput, Component, KeyCode, Plugin, PreUpdate, Query, Res, ResMut,
        Resource, Timer, Update,
    },
};
use bevy_spritesheet_animation::prelude::*;

#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PoseStyle {
    #[default]
    Stepped,
    Smooth,
}

impl PoseStyle {
    // All actors use this cadence unless the motion needs a specific exposure.
    pub const DEFAULT_FPS: f32 = 12.0;
    pub const IDLE_FPS: f32 = 8.0;
    pub const ATTACK_FPS: f32 = 16.0;
    pub const WING_FPS: f32 = 18.0;

    /// Sample authored poses on the clip timeline without changing its duration.
    pub fn frame(self, frame: f32, keys: &[f32]) -> f32 {
        match self {
            Self::Smooth => frame,
            Self::Stepped => keys
                .iter()
                .copied()
                .rev()
                .find(|&key| key <= frame)
                .unwrap_or(0.0),
        }
    }

    pub fn fraction(self, timer: &Timer) -> f32 {
        if self == Self::Smooth || timer.is_finished() {
            return timer.fraction();
        }
        self.sample(timer.elapsed_secs(), Self::DEFAULT_FPS) / timer.duration().as_secs_f32()
    }

    pub fn sample(self, seconds: f32, fps: f32) -> f32 {
        match self {
            Self::Stepped => (seconds * fps).floor() / fps,
            Self::Smooth => seconds,
        }
    }
}

fn toggle_poses(keys: Res<ButtonInput<KeyCode>>, mut style: ResMut<PoseStyle>) {
    if keys.just_pressed(KeyCode::F7) {
        *style = match *style {
            PoseStyle::Stepped => PoseStyle::Smooth,
            PoseStyle::Smooth => PoseStyle::Stepped,
        };
        bevy::log::info!("Character poses: {:?}", *style);
    }
}

pub struct AnimationPlugin;

impl Plugin for AnimationPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(SpritesheetAnimationPlugin)
            .init_resource::<PoseStyle>()
            .add_systems(PreUpdate, toggle_poses.after(InputSystems));
        app.add_systems(
            Update,
            (animation_state).run_if(in_state(GameState::InGame)),
        );
    }
}

#[derive(Component, PartialEq, Debug, Clone)]
pub struct Animations(pub HashMap<String, Handle<Animation>>);

#[derive(Component, PartialEq, Debug, Clone)] //And statefull
pub struct DirectionalAnimations(pub HashMap<State, HashMap<Direction, Handle<Animation>>>);

pub fn animation_state(
    mut query: Query<(
        &DirectionalAnimations,
        &mut SpritesheetAnimation,
        &State,
        &Direction,
    )>,
) {
    for (animations, mut spritesheet, state, direction) in query.iter_mut() {
        if let Some(state_animations) = animations.0.get(state) {
            if let Some(anim) = state_animations.get(direction) {
                if *anim != spritesheet.animation {
                    spritesheet.switch(anim.clone());
                }
            }
        }
    }
}

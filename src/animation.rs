use bevy::{input::InputSystems, prelude::*};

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
        info!("Character poses: {:?}", *style);
    }
}

pub struct AnimationPlugin;

impl Plugin for AnimationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PoseStyle>()
            .add_systems(PreUpdate, toggle_poses.after(InputSystems));
    }
}

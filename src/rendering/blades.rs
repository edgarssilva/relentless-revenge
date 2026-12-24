//! Set 02.1 blade presentation. Only the mesh children roll. Animated
//! wrist nodes, channel anchors and attack trajectories stay authoritative.
use super::plugin::PixelWorldCamera;
use bevy::{prelude::*, transform::helper::TransformHelper};

pub(crate) fn enabled() -> bool {
    std::env::args_os().any(|arg| arg == "--blade-study")
}

#[derive(Component)]
pub(crate) struct Blade {
    axis: Vec3,
    roll: f32,
}

impl Blade {
    pub(crate) fn new(side: f32) -> Self {
        // set_021.py's palm-to-point vector converted from Blender to glTF.
        Self {
            axis: Vec3::new(side * 2.69, -7.7, 0.).normalize(),
            roll: 0.,
        }
    }

    fn orient(&mut self, view: Vec3, dt: f32) -> Quat {
        // Measure from the authored face. Measuring from the rolled face
        // can trap a blade at its limit after the player changes heading.
        let x = view.z;
        let y = self.axis.cross(Vec3::Z).dot(view);
        // Leave end-on views alone. At the edge, stick with the current
        // side until the opposite face is clearly closer to the camera.
        if x * x + y * y > 0.04 {
            let mut angle = (y * x.signum()).atan2(x.abs());
            if x.abs() < 0.08 && self.roll.abs() > 0.1 {
                angle = angle.abs().copysign(self.roll);
            }
            // Preserve a 25° cone of authored motion, then ease the roll.
            let target = angle - angle.clamp(-0.44, 0.44);
            self.roll += (target - self.roll).clamp(-9.0 * dt, 9.0 * dt);
        }
        Quat::from_axis_angle(self.axis, self.roll)
    }
}

pub(super) fn face_camera(
    mut blades: Query<(Entity, &Children, &mut Blade)>,
    camera: Query<Entity, With<PixelWorldCamera>>,
    mut transforms: ParamSet<(TransformHelper, Query<&mut Transform, With<Mesh3d>>)>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut disabled: Local<bool>,
) {
    if keys.just_pressed(KeyCode::F9) {
        *disabled = !*disabled;
    }
    let Ok(camera) = camera.single() else { return };
    let Ok(camera) = transforms.p0().compute_global_transform(camera) else {
        return;
    };
    for (entity, children, mut blade) in &mut blades {
        let Ok(wrist) = transforms.p0().compute_global_transform(entity) else {
            continue;
        };
        let view = wrist.rotation().inverse() * *camera.back();
        let rotation = if *disabled {
            blade.roll = 0.;
            Quat::IDENTITY
        } else {
            blade.orient(view, time.delta_secs())
        };
        for child in children.iter() {
            if let Ok(mut local) = transforms.p1().get_mut(child) {
                local.rotation = rotation;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orbit_cannot_invert_the_grip() {
        let mut blade = Blade::new(1.);
        for step in 0..720 {
            let view = Quat::from_axis_angle(blade.axis, (step as f32).to_radians()) * Vec3::Z;
            let q = blade.orient(view, 1. / 60.);
            assert!((q * Vec3::Z).z > 0.);
        }
    }

    #[test]
    fn blade_recovers_after_crossing_an_edge_on_view() {
        for side in [-1., 1.] {
            let mut blade = Blade::new(side);
            for angle in [90_f32, 151., 180., 0.] {
                let view = Quat::from_axis_angle(blade.axis, angle.to_radians()) * Vec3::Z;
                let mut pose = Quat::IDENTITY;
                for _ in 0..24 {
                    pose = blade.orient(view, 1. / 60.);
                }
                assert!((pose * Vec3::Z).dot(view).abs() > 0.9);
            }
            assert!(blade.roll.abs() < 1e-5);
        }
    }

    #[test]
    fn both_blades_expose_their_faces_without_moving_the_tip() {
        for side in [-1., 1.] {
            let mut blade = Blade::new(side);
            let edge = blade.axis.cross(Vec3::Z);
            let mut q = Quat::IDENTITY;
            for _ in 0..30 {
                q = blade.orient(edge, 1. / 60.);
            }
            assert!((q * blade.axis).abs_diff_eq(blade.axis, 1e-5));
            assert!((q * Vec3::Z).dot(edge).abs() > 0.9);
            assert_eq!(blade.orient(blade.axis, 1. / 60.), q);
        }
    }
}

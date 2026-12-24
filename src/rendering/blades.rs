//! Turns the flat of each blade toward the camera. Only the mesh children roll, so
//! the poses, the grips and the points stay where the animation puts them.
use super::plugin::PixelWorldCamera;
use bevy::{prelude::*, transform::helper::TransformHelper};

/// Sits on the node of a blade, which stands up in its own axes.
#[derive(Component, Default)]
pub(crate) struct Blade {
    roll: f32,
}

impl Blade {
    const AXIS: Vec3 = Vec3::Y;

    fn orient(&mut self, view: Vec3, dt: f32) -> Quat {
        // Measure from the authored face. Measuring from the rolled face
        // can trap a blade at its limit after the player changes heading.
        let x = view.z;
        let y = Self::AXIS.cross(Vec3::Z).dot(view);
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
        Quat::from_axis_angle(Self::AXIS, self.roll)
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
        let mut blade = Blade::default();
        for step in 0..720 {
            let view = Quat::from_axis_angle(Blade::AXIS, (step as f32).to_radians()) * Vec3::Z;
            let q = blade.orient(view, 1. / 60.);
            assert!((q * Vec3::Z).z > 0.);
        }
    }

    #[test]
    fn blade_recovers_after_crossing_an_edge_on_view() {
        let mut blade = Blade::default();
        for angle in [90_f32, 151., 180., 0.] {
            let view = Quat::from_axis_angle(Blade::AXIS, angle.to_radians()) * Vec3::Z;
            let mut pose = Quat::IDENTITY;
            for _ in 0..24 {
                pose = blade.orient(view, 1. / 60.);
            }
            assert!((pose * Vec3::Z).dot(view).abs() > 0.9);
        }
        assert!(blade.roll.abs() < 1e-5);
    }

    #[test]
    fn a_blade_shows_its_face_without_moving_the_tip() {
        let mut blade = Blade::default();
        let edge = Blade::AXIS.cross(Vec3::Z);
        let mut q = Quat::IDENTITY;
        for _ in 0..30 {
            q = blade.orient(edge, 1. / 60.);
        }
        assert!((q * Blade::AXIS).abs_diff_eq(Blade::AXIS, 1e-5));
        assert!((q * Vec3::Z).dot(edge).abs() > 0.9);
        assert_eq!(blade.orient(Blade::AXIS, 1. / 60.), q);
    }
}

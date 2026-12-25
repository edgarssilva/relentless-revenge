use bevy::{
    prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef, sprite_render::Material2d,
};

// Two texels for the outline kernel, plus one exposed by the fractional crop.
pub(super) const GUARD_TEXELS: u32 = 3;

/// A render-only child of a grounded actor whose origin is snapped in screen space.
#[derive(Component)]
pub(crate) struct PixelSnappedVisual;

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(super) struct PixelCanvas {
    // Crop.xy is the crop offset in source texels, .z is the guard band width.
    #[uniform(0)]
    pub crop: Vec3,
    // Border around the world: how hurt, how much Revenge, seconds, reach in pixels.
    #[uniform(0)]
    pub border: Vec4,
    // The Rage bar, which smokes: where its left part ends, where its right part starts, zero to
    // one. In Revenge, where the purple starts and ends. The last number is one in Revenge.
    #[uniform(0)]
    pub bars: Vec3,
    // The mist behind a menu: how far it has rolled in, zero to one, and seconds.
    #[uniform(0)]
    pub menu: Vec2,
    #[texture(1)]
    #[sampler(2)]
    pub image: Handle<Image>,
}

impl Material2d for PixelCanvas {
    fn fragment_shader() -> ShaderRef {
        "embedded://isometric/rendering/shaders/canvas.wesl".into()
    }
}

// WindowSize orthographic projection uses 'scale' world units per target texel.
pub(super) fn snap_translation(translation: Vec3, rotation: Quat, scale: f32) -> (Vec3, Vec2) {
    let local = rotation.inverse() * translation;
    let texels = local.truncate() / scale;
    let snapped = texels.round();
    let remainder = texels - snapped;

    // Camera space Y points up. Texture rows increase down.
    let crop_offset = Vec2::new(remainder.x, -remainder.y);
    (
        translation - rotation * (remainder * scale).extend(0.0),
        crop_offset,
    )
}

pub(super) fn grounded_visual_offset(translation: Vec3, rotation: Quat, scale: f32) -> Vec3 {
    let (snapped, _) = snap_translation(translation, rotation, scale);
    let offset = snapped - translation;

    // Moving along the orthographic view axis changes depth without shifting the image.
    // Use it to keep the visual at the actor's original world height.
    let view_axis = rotation * Vec3::Z;
    if view_axis.z.abs() < 0.1 {
        return offset;
    }
    offset - view_axis * (offset.z / view_axis.z)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapping_uses_camera_axes_and_preserves_depth() {
        let rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
        let translation = rotation * Vec3::new(-1.6, 2.4, 7.0);
        let (snapped, crop) = snap_translation(translation, rotation, 1.0);

        assert!((rotation.inverse() * snapped).abs_diff_eq(Vec3::new(-2.0, 2.0, 7.0), 1e-5));
        assert!(crop.abs_diff_eq(Vec2::new(0.4, -0.4), 1e-5));
    }

    #[test]
    fn grounded_visual_snap_keeps_height_and_screen_alignment() {
        let rotation = Quat::from_rotation_x(0.7) * Quat::from_rotation_z(0.4);
        let translation = Vec3::new(1.7, -2.3, 5.2);
        let scale = 0.4;
        let offset = grounded_visual_offset(translation, rotation, scale);
        let (snapped, _) = snap_translation(translation, rotation, scale);
        let screen_offset = (rotation.inverse() * offset).truncate();
        let expected = (rotation.inverse() * (snapped - translation)).truncate();

        assert!(offset.z.abs() < 1e-5);
        assert!(screen_offset.abs_diff_eq(expected, 1e-5));
    }
}

import super::scene::{scene_depth, style, view};

// Four diagonal samples in a fixed pattern. Measure height above the tangent
// plane in world units so a sloping floor cannot occlude itself.
const TAPS = array(vec2(-2, -2), vec2(2, -2), vec2(-2, 2), vec2(2, 2));

fn occluded(pixel: vec2<i32>, depth: f32, normal: vec3<f32>, bounds: vec2<i32>) -> bool {
    let texel = 2.0 * length(view.world_from_clip[0].xyz) / f32(bounds.x + 1);
    let local = (view.view_from_world * vec4(normal, 0.0)).xyz;
    var count = 0u;
    for (var i = 0u; i < 4u; i += 1u) {
        let offset = TAPS[i];
        let sample = textureLoad(scene_depth, clamp(pixel + offset, vec2(0), bounds), 0);
        let dz = (sample - depth) * style.depth_range;
        let delta = vec3(vec2<f32>(offset) * vec2(texel, -texel), dz);
        if sample > 0.0 && abs(dz) < 10.0 * texel && dot(local, delta) > 0.65 * texel {
            count += 1u;
        }
    }
    return count >= 2u;
}

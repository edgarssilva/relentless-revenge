import super::scene::{depth_of, scene_depth, style, view};
import super::colors::{EYE_1, EYE_2, EYE_3};

// The core, the glow around it and the tip. The model itself carries no eye color.
// Draw a tapered slash in head units. The bright core and longer wisp are
// separate bands, so the highlight stays crisp at every pixel density.
fn eye_light(world: vec3<f32>, color: vec3<f32>, front: ptr<function, f32>) -> vec3<f32> {
    if style.eye.w == 0.0 { return color; }
    let p = (view.view_from_world * vec4(world - style.eye.xyz, 0.0)).xyz / style.eye.w;
    if max(abs(p.x), abs(p.y)) > 3.2 || p.z > 0.24 { return color; }

    let axis = style.eye_axis;
    let reach = max(0.001, length(axis.xy));
    let direction = axis.xy / reach;
    let x = dot(p.xy, direction);
    let y = abs(dot(p.xy, vec2(-direction.y, direction.x)));
    let facing = smoothstep(0.12, 0.5, axis.w);
    let tip = reach * (0.65 + 0.35 * facing + 0.23 * style.electricity.y);
    if x < -0.69 || x > tip || y > 0.36 { return color; }

    // A pillar can hide the source even when the end of the flare is clear.
    let clip = view.clip_from_world * vec4(style.eye.xyz, 1.0);
    let uv = clip.xy / clip.w * vec2(0.5, -0.5) + 0.5;
    let size = vec2<f32>(textureDimensions(scene_depth));
    let depth = textureLoad(scene_depth, vec2<i32>(uv * size), 0);
    if (depth - clip.z / clip.w) * style.depth_range > 0.25 * style.eye.w { return color; }

    let width = max(0.0, 1.0 - abs(x) / (0.45 + 0.24 * facing));
    if y < 0.30 * sqrt(width) && p.z > -0.62 {
        *front = max(*front, depth_of(style.eye.xyz));
        return select(EYE_3, EYE_1, y < 0.21 * width + 0.045);
    }
    let pixel = 2.0 / (view.clip_from_view[1].y * size.y * style.eye.w);
    let thin = max(0.53 * pixel, 0.15 - 0.11 * x / tip);
    if x > 0.0 && y <= thin && p.z <= 0.24 + axis.z * x / reach {
        *front = max(*front, depth_of(style.eye.xyz));
        return select(EYE_3, EYE_2, x < 0.58 * tip);
    }
    return color;
}

import super::scene::{depth_of, scene_depth, style, view};
import super::colors::{EYE_1, EYE_2, EYE_3, REVENGE_EYE_1, REVENGE_EYE_2, REVENGE_EYE_3};

// The core, the glow around it and the tip. The model itself carries no eye color.
// Draw a tapered slash in head units. The bright core and longer wisp are
// separate bands, so the highlight stays crisp at every pixel density.
fn eye_light(world: vec3<f32>, color: vec3<f32>, front: ptr<function, f32>) -> vec3<f32> {
    let one = one_eye(world, color, front, style.eye, style.eye_axis);
    return one_eye(world, one, front, style.right_eye, style.right_eye_axis);
}

fn one_eye(world: vec3<f32>, color: vec3<f32>, front: ptr<function, f32>, eye: vec4<f32>, axis: vec4<f32>) -> vec3<f32> {
    if eye.w == 0.0 { return color; }
    let p = (view.view_from_world * vec4(world - eye.xyz, 0.0)).xyz / eye.w;
    if max(abs(p.x), abs(p.y)) > 3.2 || p.z > 0.24 { return color; }

    let reach = max(0.001, length(axis.xy));
    let direction = axis.xy / reach;
    let x = dot(p.xy, direction);
    let y = abs(dot(p.xy, vec2(-direction.y, direction.x)));
    let facing = smoothstep(0.12, 0.5, axis.w);
    // In Revenge they burn, and the ends lick up and down like flames.
    let rage = style.smoke_now.y > 0.5;
    let lick = select(0.0, 0.2 * sin(floor(style.electricity.x * 10.0) * 2.4 + eye.x), rage);
    let tip = reach * (0.65 + 0.35 * facing + 0.23 * style.electricity.y + lick);
    if x < -0.69 || x > tip || y > 0.36 { return color; }

    // A pillar can hide the source even when the end of the flare is clear.
    let clip = view.clip_from_world * vec4(eye.xyz, 1.0);
    let uv = clip.xy / clip.w * vec2(0.5, -0.5) + 0.5;
    let size = vec2<f32>(textureDimensions(scene_depth));
    let depth = textureLoad(scene_depth, vec2<i32>(uv * size), 0);
    if (depth - clip.z / clip.w) * style.depth_range > 0.25 * eye.w { return color; }

    let width = max(0.0, 1.0 - abs(x) / (0.45 + 0.24 * facing));
    if y < 0.30 * sqrt(width) && p.z > -0.62 {
        *front = max(*front, depth_of(eye.xyz));
        return select(select(EYE_3, REVENGE_EYE_3, rage), select(EYE_1, REVENGE_EYE_1, rage), y < 0.21 * width + 0.045);
    }
    let pixel = 2.0 / (view.clip_from_view[1].y * size.y * eye.w);
    let thin = max(0.53 * pixel, 0.15 - 0.11 * x / tip);
    if x > 0.0 && y <= thin && p.z <= 0.24 + axis.z * x / reach {
        *front = max(*front, depth_of(eye.xyz));
        return select(select(EYE_3, REVENGE_EYE_3, rage), select(EYE_2, REVENGE_EYE_2, rage), x < 0.58 * tip);
    }
    return color;
}

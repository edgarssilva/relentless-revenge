import super::scene::view;
import bevy_render::view::position_ndc_to_world;

const SHAFT_SAMPLES = 10u;

fn integrate_shaft(
    floor_offset: vec2<f32>,
    ray_offset: vec2<f32>,
    above_floor: f32,
    base: vec2<f32>,
    slope: vec2<f32>,
    widths: vec2<f32>,
) -> f32 {
    // In coordinates that follow the beam, intersect the view ray with its widest cylinder.
    let origin = floor_offset - base;
    let direction = ray_offset - slope;
    let rate_squared = dot(direction, direction);
    let closest_z = -dot(origin, direction) / rate_squared;
    let closest = origin + direction * closest_z;
    let radius_squared = widths.x * widths.x - dot(closest, closest);
    if radius_squared <= 0.0 {
        return 0.0;
    }

    let half_height = sqrt(radius_squared / rate_squared);
    let start = max(above_floor, closest_z - half_height);
    let end = closest_z + half_height;
    if end <= start {
        return 0.0;
    }

    let step = (end - start) / f32(SHAFT_SAMPLES);
    var density = 0.0;
    for (var index = 0u; index < SHAFT_SAMPLES; index += 1u) {
        let z = start + (f32(index) + 0.5) * step;
        let width = mix(widths.x, widths.y, smoothstep(0.0, 32.0, z));
        let distance = length(origin + direction * z);
        density += 1.0 - smoothstep(0.30, 1.0, distance / width);
    }
    return density * step;
}

fn exit_light_strength(uv: vec2<f32>, depth: f32, exit: vec4<f32>) -> f32 {
    let toward_camera = view.world_from_view[2].xyz;
    if exit.w == 0.0 || toward_camera.z <= 0.1 {
        return 0.0;
    }

    // Start at the first opaque surface and integrate only the visible stretch of each shaft.
    // The shafts continue upward; their source stays outside the frame as the camera pans.
    let ndc = vec3(uv * vec2(2.0, -2.0) + vec2(-1.0, 1.0), depth);
    let surface = position_ndc_to_world(ndc, view.world_from_clip);
    let ray_offset = toward_camera.xy / toward_camera.z;
    let at_floor = surface.xy + ray_offset * (exit.z - surface.z) - exit.xy;
    let above_floor = max(surface.z - exit.z, 0.0);
    let main = integrate_shaft(at_floor, ray_offset, above_floor,
        vec2(-0.9, 0.5), vec2(-0.32, -0.23), vec2(5.3, 3.0));
    let secondary = integrate_shaft(at_floor, ray_offset, above_floor,
        vec2(4.5, 3.5), vec2(-0.23, -0.26), vec2(2.4, 1.65));

    return min(max(main, secondary * 0.82) * 0.145, 0.61);
}

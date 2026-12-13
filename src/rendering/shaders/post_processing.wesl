import super::pixel_lights::illuminate;
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import super::electricity::electricity;
import super::liquid::choir_water;
import super::inverted_crown::inverted_crown;
import super::exit_light::exit_light_strength;
import bevy_render::view::position_ndc_to_world;
import super::entrance_ruins::{entrance_ruins, foreground_dust, mist};
import super::palette::nearest_swatch;

import super::scene::{scene_depth, scene_normals, scene_color, style, view};
import super::outlines::{edges, surface_normal};
import super::contact_shadows::shade_player_shadow;

const EXIT_LIGHT_SWATCH: u32 = 10u;

fn stylize_with_exit_light(
    pixel: vec2<i32>, uv: vec2<f32>, color: vec3<f32>, depth: f32, fog: vec4<f32>,
) -> vec3<f32> {
    let center = textureLoad(scene_normals, pixel, 0);
    let normal = surface_normal(center);
    let edge = edges(pixel, depth, center, normal);
    var scene = color;
    if edge.ink != 0u {
        scene = mix(style.palette[edge.ink].linear_rgb, fog.rgb, fog.a);
    } else {
        if depth > 0.0 {
            scene = nearest_swatch(color, edge.shift, style.palette);
            scene = shade_player_shadow(normal, uv, depth, scene);
        }
        // The beam and combat effects pass in front of the deep haze.
        scene = mix(scene, fog.rgb, fog.a);
        let shaft = exit_light_strength(uv, depth, style.exit_light, view);
        if shaft > 0.0 {
            let tint = style.palette[EXIT_LIGHT_SWATCH].linear_rgb;
            scene = nearest_swatch(mix(scene, tint, shaft), 0.0, style.palette);
        }
    }
    return electricity(uv, depth, normal, center.a, scene, edge.ink != 0u);
}

// Dark plates separated by incandescent channels. Quantize the crust, then
// move short horizontal streaks of light through the exposed liquid.
fn lava_basin(point: vec2<f32>, seconds: f32) -> vec3<f32> {
    let px = floor(vec2(point.x + point.y, point.x - point.y) / vec2(0.424264, 0.734847));
    let bank = floor(px / vec2(3.0, 2.0));
    let broken = mist(bank / vec2(4.0, 2.0));
    let shelf = mist(px / vec2(54.0, 27.0) + broken * 0.38);
    let channel = abs(shelf - 0.5) + (broken - 0.5) * 0.15;
    let tick = floor(seconds * 6.0);
    let streak = mist((px + vec2(tick, 0.0)) / vec2(17.0, 3.0));
    let basalt = style.palette[0].linear_rgb;
    let red = style.palette[43].linear_rgb;
    let fire = style.palette[44].linear_rgb;
    var rock = mix(basalt, red, select(0.14, 0.25, broken > 0.48));
    if channel < 0.13 {
        rock = mix(basalt, red, 0.45);
    }
    if channel < 0.085 {
        rock = mix(basalt, red, 0.85);
    }
    if channel < 0.034 && streak > 0.56 {
        rock = mix(red, fire, 0.28);
    }
    return rock;
}

// Project a horizontal surface far below the walkable plane. Sampling in world
// coordinates keeps the water and hot seams fixed when the camera tracks a dash.
fn abyss_color(world: vec3<f32>) -> vec3<f32> {
    let ray = view.world_from_view[2].xyz;
    let point = world.xy - ray.xy * ((world.z + 38.0) / max(ray.z, 0.01));
    let deep = style.palette[38].linear_rgb;
    if style.kiln_heat == 0.0 { return deep; }
    return mix(deep, lava_basin(point, style.electricity.x), smoothstep(0.0, 0.75, style.kiln_heat));
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let pixel = vec2<i32>(in.position.xy);
    let sample = textureLoad(scene_color, pixel, 0);
    let depth = textureLoad(scene_depth, pixel, 0);
    let size = vec2<f32>(textureDimensions(scene_color));
    let has_ruins = style.ruins.w > 0.0;
    var fog = vec4(0.0);
    let ndc = vec3(in.uv * vec2(2.0, -2.0) + vec2(-1.0, 1.0), depth);
    let world = position_ndc_to_world(ndc, view.world_from_clip);
    if depth == 0.0 || world.z < -5.0 {
        var background = style.palette[0].linear_rgb;
        if has_ruins {
            background = entrance_ruins(
                pixel, size, style.ruins, view, style.palette, style.guard_texels,
                style.entrance_floor, style.exit_light.xyz,
            );
        } else if style.abyss == 3u {
            background = inverted_crown(pixel, size);
        } else if style.abyss != 0u {
            background = abyss_color(world);
        }
        let fade = smoothstep(5.0, 38.0, -world.z);
        fog = vec4(background, select(0.23 + 0.77 * fade, 1.0, depth == 0.0));
    }
    var color = mix(sample.rgb, fog.rgb, fog.a);
    if style.enabled != 0u {
        color = stylize_with_exit_light(pixel, in.uv, sample.rgb, depth, fog);
    }
    let basin = depth == 0.0 || world.z < -8.5;
    let flooded = style.abyss == 1u || (basin && style.abyss == 2u && style.kiln_heat < 0.75);
    if style.enabled != 0u && flooded && !has_ruins {
        let water = choir_water(pixel, size, world, depth, color, basin);
        let heat = select(0.0, smoothstep(0.0, 0.75, style.kiln_heat), basin);
        color = mix(water, color, heat);
    }
    if has_ruins {
        // Composite over the completed world image so motes also cross the arena.
        let opacity = foreground_dust(pixel, size, style.ruins, view, style.guard_texels);
        color += max(style.palette[9].linear_rgb - color, vec3(0.0)) * opacity;
    }
    if style.enabled != 0u && style.light_count > 0u {
        let normal = surface_normal(textureLoad(scene_normals, pixel, 0));
        color = illuminate(world, depth, normal, color);
    }
    return vec4(color, sample.a);
}

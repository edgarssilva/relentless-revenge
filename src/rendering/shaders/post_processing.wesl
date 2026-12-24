import super::descent::{descent, impact_dust, cathedral_windows, crypt_depths, garden_depths};
import super::pixel_lights::illuminate;
import super::portal::{portal_surface, portal_tint};
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import super::electricity::{electricity, portal_energy};
import super::eye::eye_light;
import super::liquid::{choir_water, lava_basin, basin_pixel};
import super::inverted_crown::inverted_crown;
import super::exit_light::exit_light_strength;
import bevy_render::view::position_ndc_to_world;
import super::entrance_ruins::{entrance_ruins, foreground_dust};
import super::palette::nearest_swatch;

import super::scene::{scene_depth, scene_normals, scene_color, style, view};
import super::outlines::{edges, surface_normal, player_palette, dagger};
import super::dagger_glow::dagger_light;
import super::contact_shadows::shade_player_shadow;

fn stylize_with_exit_light(
    pixel: vec2<i32>, uv: vec2<f32>, color: vec3<f32>, depth: f32, fog: vec4<f32>, exact: bool, incident: ptr<function, vec3<f32>>,
) -> vec3<f32> {
    let center = textureLoad(scene_normals, pixel, 0);
    let normal = surface_normal(center);
    let edge = edges(pixel, depth, center, normal);
    var scene = color;
    if edge.ink != 0u {
        scene = mix(style.palette[edge.ink].linear_rgb, fog.rgb, fog.a);
    } else {
        // The hero already chose an exact swatch in the forward pass.
        if depth > 0.0 && !exact && !player_palette(center) {
            scene = nearest_swatch(color, edge.shift, style.palette);
            scene = shade_player_shadow(normal, uv, depth, scene);
        }
        // The beam and combat effects pass in front of the deep haze.
        scene = mix(scene, fog.rgb, fog.a);
        let shaft = exit_light_strength(uv, depth, style.exit_light, view);
        if shaft > 0.0 {
            let tint = portal_tint();
            *incident += max(tint - scene, vec3(0.0)) * shaft * style.exit_light.w * select(0.25, 0.045, style.shaft_region == 0u);
        }
    }
    let electric = electricity(uv, depth, normal, center.a, scene, edge.ink != 0u);
    *incident += max(electric - scene, vec3(0.0));
    return scene;
}

// Project a horizontal surface far below the walkable plane. Sampling in world
// coordinates keeps the water and hot seams fixed when the camera tracks a dash.
fn abyss_color(world: vec3<f32>) -> vec3<f32> {
    let ray = view.world_from_view[2].xyz;
    let point = world.xy - ray.xy * ((world.z + 38.0) / max(ray.z, 0.01));
    let deep = style.palette[38].linear_rgb;
    if style.kiln_heat == 0.0 { return deep; }
    return mix(deep, lava_basin(basin_pixel(point), style.electricity.x), smoothstep(0.0, 0.75, style.kiln_heat));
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
    // The deck occludes the diver as they go through the mouth. Once
    // below its underside the diver is in the shaft, outside the basin.
    let diver = style.shaft.x > 0.0 && u32(round(textureLoad(scene_normals, pixel, 0).a * 3.0)) == 1u;
    if !diver && (depth == 0.0 || world.z < -5.0) {
        var background = style.palette[0].linear_rgb;
        if has_ruins {
            background = entrance_ruins(
                pixel, size, style.ruins, view, style.palette, style.guard_texels,
                style.entrance_floor, style.exit_light.xyz,
            );
        } else if style.abyss == 6u {
            background = garden_depths(vec2<f32>(pixel) + floor(view.world_position.xy * 0.12));
        } else if style.abyss == 5u {
            background = crypt_depths(vec2<f32>(pixel) + floor(view.world_position.xy * 0.12));
        } else if style.abyss == 4u {
            background = cathedral_windows(vec2<f32>(pixel) + floor(view.world_position.xy * 0.12));
        } else if style.abyss == 3u {
            background = inverted_crown(pixel, size);
        } else if style.abyss != 0u {
            background = abyss_color(world);
        }
        let fade = smoothstep(5.0, 38.0, -world.z);
        fog = vec4(background, select(0.23 + 0.77 * fade, 1.0, depth == 0.0));
    }
    // Smears, smoke and small lightning of the daggers. See daggers.rs.
    let own = sample.a > 0.4 && sample.a < 0.6;
    var incident = vec3(0.0);
    var color = mix(sample.rgb, fog.rgb, fog.a);
    if style.enabled != 0u {
        color = stylize_with_exit_light(pixel, in.uv, sample.rgb, depth, fog, own, &incident);
    }
    let basin = depth == 0.0 || world.z < -8.5;
    let flooded = style.abyss == 1u || (basin && style.abyss == 2u && style.kiln_heat < 0.75);
    if style.enabled != 0u && flooded && !has_ruins && !diver {
        var reflection_light = vec3(0.0);
        let water = choir_water(pixel, size, world, depth, color, basin, &reflection_light);
        let heat = select(0.0, smoothstep(0.0, 0.75, style.kiln_heat), basin);
        color = mix(water, color, heat);
        incident += reflection_light * (1.0 - heat);
    }
    if style.portal.w > 0.0 && !diver {
        color = portal_surface(world, color, &incident);
    }
    if has_ruins {
        // Composite over the completed world image so motes also cross the arena.
        let opacity = foreground_dust(pixel, size, style.ruins, view, style.guard_texels);
        color += max(style.palette[9].linear_rgb - color, vec3(0.0)) * opacity;
    }
    if style.discharge > 0.0 || (style.portal.z > 0.0 && style.channel < 1.0) {
        incident += portal_energy(world, false);
    }
    let made = textureLoad(scene_normals, pixel, 0);
    let glows = own || dagger(made);
    if style.enabled != 0u && !glows && (style.light_count > 0u || any(incident > vec3(0.0))) {
        let normal = surface_normal(textureLoad(scene_normals, pixel, 0));
        color = illuminate(world, depth, normal, color, incident, player_palette(made));
    }
    if style.enabled != 0u && !glows && depth > 0.0 {
        color = dagger_light(pixel, size, world, surface_normal(made), color);
    }
    if style.enabled != 0u {
        color = eye_light(world, color);
    }
    if style.dust_frame > 0.0 && u32(round(textureLoad(scene_normals, pixel, 0).a * 3.0)) != 1u {
        color = impact_dust(world, color);
    }
    if style.shaft.x > 0.0 {
        color = descent(pixel, size, color, depth > 0.0 && world.z >= -8.1);
    }
    return vec4(color, select(sample.a, 1.0, own));
}

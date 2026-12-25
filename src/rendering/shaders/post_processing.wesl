import super::descent::{impact_dust, cathedral_windows, crypt_depths, garden_depths};
import super::pixel_lights::illuminate;
import super::portal::{portal_surface, portal_tint};
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import super::electricity::{electricity, portal_energy};
import super::eye::eye_light;
import super::liquid::{choir_water, lava_basin, basin_pixel};
import super::inverted_crown::inverted_crown;
import super::exit_light::exit_light_strength;
import bevy_render::view::position_ndc_to_world;
import super::entrance_ruins::entrance_ruins;
import super::palette::nearest_swatch;

import super::scene::{scene_depth, scene_normals, scene_color, style, view};
import super::outlines::{edges, surface_normal, player_palette, dagger, profile, Edges, PLAYER};
import super::dagger_glow::dagger_light;
import super::level_light::level_light;
import super::smoke_body::smoke_body;
import super::contact_shadows::shade_player_shadow;

// The world gets its finished surface here, before the effects: see effect_order in layers.rs.
// Outlines, flames, lightning and his eye are painted on whatever lies behind them, so
// they also write their own depth. Otherwise smoke behind him would eat his outline.
struct Surface {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

fn stylize_with_exit_light(
    uv: vec2<f32>, color: vec3<f32>, depth: f32, fog: vec4<f32>, center: vec4<f32>, edge: Edges,
    incident: ptr<function, vec3<f32>>, front: ptr<function, f32>,
) -> vec3<f32> {
    let normal = surface_normal(center);
    var scene = color;
    if edge.ink != 0u {
        scene = mix(style.palette[edge.ink].linear_rgb, fog.rgb, fog.a);
    } else {
        // The hero already chose an exact swatch in the forward pass.
        if depth > 0.0 && !player_palette(center) {
            scene = nearest_swatch(color, edge.shift, style.palette);
            scene = shade_player_shadow(normal, uv, depth, scene);
        }
        // The beam passes in front of the deep haze.
        scene = mix(scene, fog.rgb, fog.a);
        let shaft = exit_light_strength(uv, depth, style.exit_light, view);
        if shaft > 0.0 {
            let tint = portal_tint();
            *incident += max(tint - scene, vec3(0.0)) * shaft * style.exit_light.w * select(0.25, 0.045, style.shaft_region == 0u);
        }
    }
    let electric = electricity(uv, depth, normal, center.a, scene, edge.ink != 0u, front);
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
fn fragment(in: FullscreenVertexOutput) -> Surface {
    let pixel = vec2<i32>(in.position.xy);
    let sample = textureLoad(scene_color, pixel, 0);
    let made = textureLoad(scene_normals, pixel, 0);
    var depth = textureLoad(scene_depth, pixel, 0);
    // A line is drawn on whatever lies behind its owner. From here on it stands where the
    // owner stands, or the water, haze and portal behind them would cover it.
    var edge = Edges(0u, 0.0, depth);
    if style.enabled != 0u {
        edge = edges(pixel, depth, made, surface_normal(made));
        if edge.ink != 0u { depth = edge.front; }
    }
    let size = vec2<f32>(textureDimensions(scene_color));
    let has_ruins = style.ruins.w > 0.0;
    var fog = vec4(0.0);
    let ndc = vec3(in.uv * vec2(2.0, -2.0) + vec2(-1.0, 1.0), depth);
    let world = position_ndc_to_world(ndc, view.world_from_clip);
    // The deck occludes the diver as they go through the mouth. Once
    // below its underside the diver is in the shaft, outside the basin.
    let diver = style.shaft.x > 0.0 && profile(made) == PLAYER;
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
    var incident = vec3(0.0);
    var front = depth;
    var color = mix(sample.rgb, fog.rgb, fog.a);
    if style.enabled != 0u {
        color = stylize_with_exit_light(in.uv, sample.rgb, depth, fog, made, edge, &incident, &front);
    }
    let basin = depth == 0.0 || world.z < -8.5;
    let flooded = style.abyss == 1u || (basin && style.abyss == 2u && style.kiln_heat < 0.75);
    // The shallow water never covers a line, not even around feet that stand in it.
    let dry = edge.ink != 0u && !basin;
    if style.enabled != 0u && flooded && !dry && !has_ruins && !diver {
        var reflection_light = vec3(0.0);
        let water = choir_water(pixel, size, world, depth, color, basin, &reflection_light);
        let heat = select(0.0, smoothstep(0.0, 0.75, style.kiln_heat), basin);
        color = mix(water, color, heat);
        incident += reflection_light * (1.0 - heat);
    }
    if style.portal.w > 0.0 && !diver {
        color = portal_surface(world, color, &incident);
    }
    if style.discharge > 0.0 || (style.portal.z > 0.0 && style.channel < 1.0) {
        incident += portal_energy(world, false);
    }
    let glows = dagger(made);
    if style.enabled != 0u && !glows && (style.light_count > 0u || any(incident > vec3(0.0))) {
        color = illuminate(world, depth, surface_normal(made), color, incident, player_palette(made), &front);
    }
    if style.enabled != 0u && !glows && depth > 0.0 {
        color = dagger_light(pixel, size, world, surface_normal(made), color);
    }
    if style.enabled != 0u {
        color = smoke_body(pixel, color, &front);
        color = level_light(pixel, color, &front);
        color = eye_light(world, color, &front);
    }
    if style.dust_frame > 0.0 && profile(made) != PLAYER {
        color = impact_dust(world, color);
    }
    return Surface(vec4(color, sample.a), front);
}

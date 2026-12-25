import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT,
    mesh_functions::get_local_from_world,
    mesh_view_bindings::{globals, lights, view},
    mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT,
    pbr_fragment::pbr_input_from_vertex_output,
    shadows::fetch_directional_shadow,
};

import super::toon_ramp::ramp;
import super::colors::{ELITE_STRIPES_1, ELITE_STRIPES_2, KILN_CRACKS_1};
@if(VERTEX_UVS_A)
import bevy_pbr::render::pbr_bindings::base_color_texture;

import super::stone_surface::{stone_surface, stone_side, ramp_color};

fn lighting_band(in: VertexOutput, front_facing: bool) -> u32 {
    if lights.n_directional_lights == 0u {
        return 1u;
    }

    let surface = pbr_input_from_vertex_output(in, front_facing, false);
    let light = lights.directional_lights[0];
    let facing = dot(surface.N, light.direction_to_light);
    if facing < 0.30 {
        return 0u;
    }

    if (surface.flags & MESH_FLAGS_SHADOW_RECEIVER_BIT) != 0u &&
        (light.flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
        let view_z = (view.view_from_world * surface.world_position).z;
        let visibility = fetch_directional_shadow(
            0u, surface.world_position, surface.world_normal, view_z, in.position.xy,
        );
        // Keep partially covered shadow texels in a stable midtone band.
        if visibility < 0.35 {
            return 0u;
        }
        if visibility < 0.65 {
            return 1u;
        }
    }

    return select(1u, 2u, facing >= 0.72);
}

fn dagger_hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
fn dagger_noise(p: vec2<f32>) -> f32 {
    let i = floor(p); let f = fract(p); let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(dagger_hash(i), dagger_hash(i + vec2(1.0, 0.0)), u.x), mix(dagger_hash(i + vec2(0.0, 1.0)), dagger_hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

// The daggers make their own light. Six columns: body, light side, deep, claw, cracks, grip.
// Rows are in shadow, normal and in the light, then the same three for Revenge.
@if(VERTEX_UVS_A)
fn dagger_surface(in: VertexOutput, light: u32) -> vec4<f32> {
    var column = min(u32(in.uv.x * 6.0), 5u);
    var band = light;
    let along = in.uv.y;
    let rage = ramp.dagger.y;
    let swing = ramp.dagger.w;
    // Redraws eight times a second like the rest of him.
    let beat = floor(globals.time * 8.0) / 8.0;
    let p = (get_local_from_world(in.instance_index) * in.world_position).xyz;
    if ramp.dagger.x < 1.5 {
        // Heat crawls up the red blade and shows through cracks in the black claw.
        let heat = dagger_noise(vec2(p.x * 1.5, p.y * 0.75 - beat * 1.6));
        if column == 0u {
            // Barely there when calm. Wide awake, a third of the blade glows.
            let hot = heat - (0.90 - 0.32 * rage);
            if hot > 0.0 { column = 1u; band = select(0u, 1u, hot > 0.16); }
        } else if column == 3u {
            let vein = abs(dagger_noise(vec2(p.x * 1.3 + 7.0 * sign(p.z), p.y * 0.9)) - 0.5);
            let pulse = 0.5 + 0.5 * sin(p.y * 0.7 - beat * 3.0);
            if rage > 0.2 && vein < 0.055 * rage * pulse { column = 4u; band = u32(1.0 + pulse * rage * 1.4); }
        }
    } else {
        // Charge runs up the bolt. When it passes, the blade next to it lights up. Its speed never
        // changes, or it would jump with every hit. Wide awake, a second one follows it.
        let at = fract(beat * 0.7) * 1.5 - 0.1;
        let second = fract(beat * 0.7 + 0.5) * 1.5 - 0.1;
        let reach = 0.07 + 0.13 * rage;
        var near = 1.0 - abs(along - at) / reach;
        if rage > 0.55 { near = max(near, 1.0 - abs(along - second) / reach); }
        if column == 4u && near < 0.0 && rage < 0.35 { band = 0u; }
        if near > 0.0 {
            if column == 0u { band = 2u; }
            if column == 2u { column = 0u; band = 0u; }
        }
    }
    // A cut makes them brighter. The red one stays a deep red.
    if swing > 0.3 && column < 3u { band = select(2u, 1u, ramp.dagger.x < 1.5 && column == 1u); }
    return textureLoad(base_color_texture, vec2<u32>(column, min(band, 2u) + select(0u, 3u, ramp.dagger.z > 0.5)), 0);
}

fn enemy_surface(in: VertexOutput, band: u32) -> vec4<f32> {
    let p = (get_local_from_world(in.instance_index) * in.world_position).xyz;
    let base = ramp_color(band);
    // Fold the pattern across the creature's spine. Local Y is height in glTF.
    let ridge = abs(p.x) + 0.45 * p.z;
    if ramp.elite != 0u {
        let chevron = abs(fract((p.y + 0.55 * ridge) * 0.29) - 0.5);
        if chevron < 0.068 {
            let pulse = 0.5 + 0.5 * sin(globals.time * 3.0 - p.y * 0.6);
            return vec4(mix(ELITE_STRIPES_1, ELITE_STRIPES_2, pulse), 1.0);
        }
    }
    if ramp.biome == 1u {
        let gleam = sin(2.5 * p.y + sin(p.x + p.z) - globals.time * 2.0);
        if gleam > 0.91 && band > 0u {
            return ramp.accent;
        }
    } else if ramp.biome == 2u {
        let seam = abs(fract((ridge + 0.75 * sin(1.9 * p.y + p.z)) * 0.34) - 0.5);
        if seam < 0.045 {
            return ramp.accent;
        }
        if seam < 0.10 {
            return vec4(KILN_CRACKS_1, 1.0);
        }
    } else if ramp.biome == 6u {
        if sin(p.y * 3.2) + cos(ridge * 4.0) > 1.77 && band > 0u {
            return ramp.accent;
        }
    } else if ramp.biome == 5u {
        let frost = fract((p.y + 0.35 * ridge) * 0.5);
        if band > 0u && frost < 0.08 + 0.05 * sin(p.x * 4.0) {
            return ramp.accent;
        }
    } else if ramp.biome == 4u {
        let rib = abs(fract((p.y - ridge * 0.7) * 0.42) - 0.5);
        if rib < 0.045 && band > 0u {
            return mix(base, ramp.accent, 0.68);
        }
    } else if ramp.biome == 3u {
        let vein = sin(p.y * 1.8 + ridge + sin(p.z * 2.0));
        if vein > 0.94 {
            return mix(base, ramp.accent, 0.65 + 0.35 * sin(globals.time * 4.0));
        }
    }
    return base;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front_facing: bool) -> @location(0) vec4<f32> {
    let band = lighting_band(in, front_facing);
    @if(VERTEX_UVS_A) {
        // Each face of the hero points into one palette column. Use
        // exact texels so subpixel folds never sample an adjacent color.
        if ramp.dagger.x > 0.5 {
            return dagger_surface(in, band);
        }
        if ramp.outline == 1u {
            let size = textureDimensions(base_color_texture);
            // A missing texture binds the one-pixel fallback. Use the
            // charcoal ramp below until all three rows are available.
            if size.y == 3u {
                let column = min(u32(in.uv.x * f32(size.x)), size.x - 1u);
                return textureLoad(base_color_texture, vec2<u32>(column, band), 0);
            }
        }
    }
    if ramp.stone.x != 0u {
        if in.world_normal.z > 0.9 {
            return stone_surface(in.world_position.xy, band, ramp.stone.y);
        }
        let local = (get_local_from_world(in.instance_index) * in.world_position).xyz;
        return stone_side(in.world_position.xy, local.z, in.world_normal, band);
    }
    if ramp.biome != 0u || ramp.elite != 0u {
        return enemy_surface(in, band);
    }
    return ramp_color(band);
}

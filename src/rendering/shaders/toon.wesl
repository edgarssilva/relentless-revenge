import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT,
    mesh_view_bindings::{lights, view},
    mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT,
    pbr_fragment::pbr_input_from_vertex_output,
    shadows::fetch_directional_shadow,
};

import super::toon_ramp::ramp;

fn hash01(key: u32) -> f32 {
    var hash = key;
    hash = (hash ^ (hash >> 16u)) * 0x7feb352du;
    hash = (hash ^ (hash >> 15u)) * 0x846ca68bu;
    hash = hash ^ (hash >> 16u);
    return f32(hash & 0x00ffffffu) / 16777216.0;
}

fn noise_key(cell: vec2<i32>, seed: u32) -> u32 {
    let x = bitcast<u32>(cell.x) * 0x85ebca6bu;
    let y = bitcast<u32>(cell.y) * 0x9e3779b9u;
    return x ^ y ^ seed;
}

fn value_noise(coord: vec2<f32>, seed: u32) -> f32 {
    let cell = vec2<i32>(floor(coord));
    let local = smoothstep(vec2(0.0), vec2(1.0), fract(coord));
    let bottom = mix(
        hash01(noise_key(cell, seed)),
        hash01(noise_key(cell + vec2(1, 0), seed)),
        local.x,
    );
    let top = mix(
        hash01(noise_key(cell + vec2(0, 1), seed)),
        hash01(noise_key(cell + vec2(1, 1), seed)),
        local.x,
    );
    return mix(bottom, top, local.y);
}

fn seam_visible(along: f32, key: u32, density: f32) -> bool {
    let start = mix(0.0, 0.34, hash01(key ^ 11u));
    let end = mix(0.57, 0.99, hash01(key ^ 29u));
    return hash01(key) < density && along > start && along < end;
}

fn ramp_color(band: u32) -> vec4<f32> {
    return array(ramp.shadow, ramp.midtone, ramp.highlight)[band];
}

fn stone_surface(world_xy: vec2<f32>, band: u32, seed: u32) -> vec4<f32> {
    if band == 0u {
        return ramp.shadow;
    }

    // World-space rows carry across gameplay tiles and stay fixed as the camera moves.
    let row_height = mix(3.2, 4.2, hash01(seed));
    let row_coord = (world_xy.y + row_height * hash01(seed ^ 7u)) / row_height;
    let row = i32(floor(row_coord));
    let row_key = noise_key(vec2(0, row), seed);
    let slab_width = mix(5.2, 7.6, hash01(row_key ^ 19u));
    let stagger = 0.5 * f32(row & 1) + 0.28 * hash01(row_key);
    let col_coord = world_xy.x / slab_width + stagger;
    let col = i32(floor(col_coord));
    let slab_key = noise_key(vec2(col, row), seed);
    let detail = value_noise(world_xy / 15.0, seed ^ 71u);

    // Sparse joints carry the stone pattern through quiet patches.
    let seam_density = mix(0.24, 0.79, smoothstep(0.20, 0.67, detail));

    let row_boundary = floor(row_coord + 0.5);
    let col_boundary = floor(col_coord + 0.5);
    let row_distance = (row_coord - row_boundary) * row_height;
    let col_distance = (col_coord - col_boundary) * slab_width;

    // Key each segment to the joint itself so the two sides agree on gaps and endpoints.
    let along_row = world_xy.x / 5.8;
    let horizontal_key = noise_key(vec2(i32(floor(along_row)), i32(row_boundary)), seed ^ 97u);
    let vertical_key = noise_key(vec2(i32(col_boundary), row), seed ^ 137u);
    let joint_width = 0.30;
    let lip_width = 0.78;
    let horizontal = seam_visible(fract(along_row), horizontal_key, seam_density);
    let vertical = seam_visible(fract(row_coord), vertical_key, seam_density);
    if (horizontal && abs(row_distance) < joint_width) || (vertical && abs(col_distance) < joint_width) {
        return ramp_color(band - 1u);
    }

    // Pick out short ledges on the light-facing sides of a few seams.
    let lit_row_lip = horizontal && row_distance > joint_width && row_distance < lip_width &&
        hash01(horizontal_key ^ 181u) < 0.39;
    let lit_col_lip = vertical && col_distance < -joint_width && col_distance > -lip_width &&
        hash01(vertical_key ^ 181u) < 0.39;
    if band == 2u && detail > 0.55 && (lit_row_lip || lit_col_lip) {
        return ramp.stone_rim;
    }

    let local = vec2(fract(col_coord), fract(row_coord));
    let wear_center = vec2(
        mix(0.28, 0.72, hash01(slab_key ^ 53u)),
        mix(0.30, 0.70, hash01(slab_key ^ 59u)),
    );
    let wear = abs(local - wear_center);
    // Give quiet areas small patches of wear between the surviving joints.
    let wear_probability = mix(0.44, 0.26, detail);
    let wear_size = mix(0.30, 0.23, detail);
    let worn_patch = hash01(slab_key ^ 61u) < wear_probability &&
        (wear.x + 1.5 * wear.y) < wear_size;
    let subdued_slab = detail > 0.56 && hash01(slab_key ^ 43u) < 0.11;
    if band == 2u && (worn_patch || subdued_slab) {
        return ramp.midtone;
    }
    return ramp_color(band);
}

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
        if visibility < 0.5 {
            return 0u;
        }
    }

    return select(1u, 2u, facing >= 0.72);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front_facing: bool) -> @location(0) vec4<f32> {
    let band = lighting_band(in, front_facing);
    if ramp.stone.x != 0u && in.world_normal.z > 0.9 {
        return stone_surface(in.world_position.xy, band, ramp.stone.y);
    }
    return ramp_color(band);
}

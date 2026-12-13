import bevy_pbr::render::forward_io::VertexOutput;

struct Swoosh {
    ink: vec4<f32>,
    trail: vec4<f32>,
    edge: vec4<f32>,
    bevel: vec4<f32>,
    stroke: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> swing: Swoosh;

// The outside edge follows the collider. Curl the leading end inward
// and pull two uneven points out behind the broad part of the blade.
fn band(u: f32, v: f32) -> u32 {
    let t = swing.stroke.x;
    let release = smoothstep(0.40, 0.55, t);
    let tail = 0.48 * release;
    let along = (u - tail) / (1.0 - tail);
    if along <= 0.0 || along >= 1.0 {
        return 0u;
    }

    let crest = 0.36 + 0.42 * smoothstep(0.0, 0.45, t) - 0.12 * release;
    let wake = crest - along;
    let shoulder = 1.0 - smoothstep(0.0, 0.46, abs(wake));
    let taper = smoothstep(0.0, 0.38, along) * smoothstep(0.0, 0.26, 1.0 - along);
    let width = swing.stroke.z * (0.25 + 0.74 * shoulder) * taper
        * (0.77 + 0.23 * smoothstep(0.0, 0.15, t)) * (1.0 - 0.44 * release);
    let curl = smoothstep(0.75, 1.0, along);
    let depth = v - 0.34 * curl * curl - 0.055 * (1.0 - taper);

    // A long inner whisker joins the shoulder, separated by open pixels.
    let spur = 1.0 - abs(wake - 0.26) / 0.26;
    let gap = depth - width - 0.37 * wake;
    if wake > 0.0 && abs(gap) < 0.088 * spur * (1.0 - 0.55 * release) {
        return select(1u, 3u, abs(gap) < 0.057 * spur);
    }
    if depth < 0.0 || depth > width || width < 0.014 {
        return 0u;
    }
    let ink = min(swing.stroke.w, width * 0.2);
    if depth < ink || depth > width - ink {
        return 1u;
    }

    let across = depth / width;
    let notch = 1.0 - abs(wake - 0.21) / 0.19;
    if abs(across - (1.04 - 1.85 * wake)) < 0.19 * notch {
        return 0u;
    }
    if across < 0.26 && shoulder > 0.55 {
        return 4u;
    }
    return select(2u, 3u, across < 0.46 + 0.25 * shoulder);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let direction = swing.stroke.y;
    let u = select(in.uv.x, 1.0 - in.uv.x, direction < 0.0);
    var shade = band(u, in.uv.y);
    if direction == 0.0 {
        shade = max(shade, band(1.0 - u, in.uv.y));
    }
    if shade == 0u {
        discard;
    }
    if shade == 1u {
        return swing.ink;
    }
    if shade == 4u {
        return swing.bevel;
    }
    return select(swing.trail, swing.edge, shade == 3u);
}

import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
import super::colors::{RED_MIST, BLUE_MIST, REVENGE_MIST, MENU_RED, MENU_BLUE, MENU_BEHIND};

struct Canvas {
    crop: vec3<f32>,
    // How hurt, how much Revenge, seconds, reach in pixels.
    border: vec4<f32>,
    // Where red ends and blue starts, or the two ends of the purple. Then one in Revenge.
    bars: vec3<f32>,
    // How far the mist of a menu has rolled in, zero to one, and seconds.
    menu: vec2<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> view: Canvas;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var canvas: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var nearest: sampler;

// How strong the six flat tones of each mist are, from the inside to the very edge.
const RED_STRENGTH = array(0.14, 0.28, 0.42, 0.54, 0.66, 0.76);
const REVENGE_STRENGTH = array(0.10, 0.20, 0.29, 0.36, 0.44, 0.51);
const BLUE_STRENGTH = array(0.12, 0.24, 0.35, 0.45, 0.55, 0.64);

const MENU_STRENGTH = array(0.32, 0.59, 0.80, 0.92, 0.96);

fn grain(p: vec2<f32>) -> f32 {
    var q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn cloud(p: vec2<f32>) -> f32 {
    let i = floor(p); let f = fract(p); let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(grain(i), grain(i + vec2(1.0, 0.0)), u.x), mix(grain(i + vec2(0.0, 1.0)), grain(i + vec2(1.0, 1.0)), u.x), u.y);
}
fn rough(p: vec2<f32>) -> f32 { return cloud(p) * 0.64 + cloud(p * 2.03 + vec2(9.0, 4.0)) * 0.36; }
// How many pixels in from the edge of the 640x360 picture, with rounded corners.
fn rim(p: vec2<f32>) -> f32 {
    let q = abs(p - vec2(320.0, 180.0)) - vec2(250.0, 110.0);
    return 70.0 - length(max(q, vec2(0.0))) - min(max(q.x, q.y), 0.0);
}

// Smoke in game pixels: flat tones broken up into short dashes like the water. Returns the tone, 0 is none.
fn dashes(p: vec2<f32>, depth: f32, reach: f32, seed: f32, time: f32, amount: f32) -> i32 {
    if depth > reach * 1.5 { return 0; }
    let t = floor(time * 8.0) / 8.0;
    let warp = rough(p / 90.0 + vec2(t * 0.10 + seed, -t * 0.07));
    let thick = smoothstep(0.22, 0.78, rough(p / 58.0 + warp * 1.8 + vec2(seed, -t * 0.12)));
    let body = clamp(1.0 - depth / (reach * (0.76 + 0.44 * thick)), 0.0, 1.0);
    let short = floor(p.y / 2.0); let long = floor(p.y / 4.0);
    let dash = cloud(vec2(p.x / 15.0 + grain(vec2(short, seed)) * 90.0 + t * 0.5, short * 7.3)) * 0.55
        + cloud(vec2(p.x / 34.0 + grain(vec2(long, seed + 3.0)) * 90.0 - t * 0.3, long * 5.1)) * 0.45;
    // Fading takes away one tone after the other.
    let v = (body * (0.84 + 0.16 * thick) + (dash - 0.5) * 0.26 * smoothstep(0.0, 0.3, body)) * amount;
    return i32(v > 0.10) + i32(v > 0.22) + i32(v > 0.35) + i32(v > 0.50) + i32(v > 0.65) + i32(v > 0.82);
}

// The mist of a menu, solid at the side of the screen. `inside` is how many pixels it still
// reaches past this one. The same short dashes, and an edge that wanders slowly.
fn menu_mist(p: vec2<f32>, inside: f32, seed: f32, time: f32) -> i32 {
    let t = floor(time * 6.0) / 6.0;
    let row = floor(p.y / 2.0);
    let wander = 26.0 * (cloud(vec2(p.y / 51.0 + t * 0.10, seed)) - 0.5) + 14.0 * (cloud(vec2(p.y / 19.0 - t * 0.14, seed + 5.0)) - 0.5);
    let own = grain(vec2(row, seed));
    let long = 6.0 + 9.0 * grain(vec2(row, seed + 2.0));
    let dash = grain(vec2(floor((p.x + own * 90.0 + t * (1.0 + 3.0 * own)) / long), row + seed));
    return clamp(i32(ceil(((inside + wander) / 80.0 + (dash - 0.5) * 0.3) * 5.0)), 0, 5);
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(canvas));
    let guard = vec2(view.crop.z);
    let texel = guard + view.crop.xy + mesh.uv * (size - 2.0 * guard);
    var color = textureSample(canvas, nearest, texel / size).rgb;
    let hurt = view.border.x; let revenge = view.border.y; let time = view.border.z; let reach = view.border.w;
    let smoking = view.bars.z > 0.5 || view.bars.x > 0.001 || view.bars.y < 0.999;
    let menu = view.menu.x;
    if hurt + revenge > 0.0 || smoking || menu > 0.0 {
        // Mixed as seen on screen, so it is as strong over a dark sea as over pale stone.
        var seen = pow(color, vec3(1.0 / 2.2));
        let p = floor(mesh.uv * vec2(640.0, 360.0)) + 0.5;
        var reds = RED_MIST; var red_strength = RED_STRENGTH;
        var blues = BLUE_MIST; var blue_strength = BLUE_STRENGTH;
        var storms = REVENGE_MIST; var storm_strength = REVENGE_STRENGTH;
        // The border leaves the top to the bar and closes around it like a U.
        // It climbs into the corners and thins out along the top, where the mist of the bar takes over.
        let side = min(p.x, 640.0 - p.x);
        let corner = 0.88 * (1.0 - smoothstep(24.0, 150.0, side));
        // All of it steps back behind a menu.
        let calm = 1.0 - menu;
        let open = max(smoothstep(4.0, 92.0, p.y), corner) * calm;
        let depth = rim(p);
        if revenge > 0.0 {
            // Purple steps back while red shows, or the two would mix to pink.
            let storm = min(revenge, 1.25) * (1.0 - 0.8 * min(hurt * 1.5, 1.0));
            let n = dashes(p, depth, reach * (0.45 + 0.50 * revenge), 8.0, time, min(storm * 1.35, 1.0) * open);
            if n > 0 { seen = mix(seen, storms[n - 1], storm_strength[n - 1]); }
        }
        if hurt > 0.0 {
            let n = dashes(p, depth, reach * (0.70 + 0.35 * hurt), 41.0, time, min(hurt * 1.5, 1.0) * open);
            if n > 0 { seen = mix(seen, reds[n - 1], red_strength[n - 1]); }
        }
        // The bar smokes: mist hangs under each side in its own color, more as it fills.
        if smoking {
            let left = view.bars.x * 640.0; let right = view.bars.y * 640.0;
            let below = max(p.y - 4.0, 0.0);
            if view.bars.z > 0.5 {
                let cover = smoothstep(left - 4.0, left + 40.0, p.x) * (1.0 - smoothstep(right - 40.0, right + 4.0, p.x));
                let n = dashes(p, below, 30.0 + 14.0 * min(revenge, 1.25), 23.0, time, 0.85 * cover * calm);
                if n > 0 { seen = mix(seen, storms[n - 1], storm_strength[n - 1]); }
            } else {
                let red = (1.0 - smoothstep(left - 46.0, left + 2.0, p.x)) * smoothstep(0.0, 0.08, view.bars.x);
                let r = dashes(p, below, 14.0 + 18.0 * view.bars.x, 23.0, time, 0.80 * red * calm);
                if r > 0 { seen = mix(seen, reds[r - 1], red_strength[r - 1] * 0.8); }
                let blue = smoothstep(right - 2.0, right + 46.0, p.x) * smoothstep(0.0, 0.08, 1.0 - view.bars.y);
                let b = dashes(p, below, 14.0 + 18.0 * (1.0 - view.bars.y), 57.0, time, 0.80 * blue * calm);
                if b > 0 { seen = mix(seen, blues[b - 1], blue_strength[b - 1] * 0.8); }
            }
        }
        color = pow(seen, vec3(2.2));
        if menu > 0.0 {
            // Exact here, or its near black would turn into plain black.
            seen = select(1.055 * pow(color, vec3(1.0 / 2.4)) - 0.055, color * 12.92, color <= vec3(0.0031308));
            var left_tones = MENU_RED; var right_tones = MENU_BLUE; var strength = MENU_STRENGTH;
            let world = mix(seen, MENU_BEHIND, 0.15 * menu);
            seen = world;
            let l = menu_mist(p, 258.0 * menu - 60.0 * calm - p.x, 3.0, view.menu.y);
            if l > 0 { seen = mix(world, left_tones[l - 1], strength[l - 1]); }
            let r = menu_mist(p, 252.0 * menu - 60.0 * calm - (640.0 - p.x), 71.0, view.menu.y);
            if r > 0 { seen = mix(world, right_tones[r - 1], strength[r - 1]); }
            color = select(pow((seen + 0.055) / 1.055, vec3(2.4)), seen / 12.92, seen <= vec3(0.04045));
        }
    }
    return vec4(color, 1.0);
}

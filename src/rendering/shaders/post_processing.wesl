import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import super::palette::{nearest_swatch, INK_SWATCH, Palette};

struct PixelStyle {
    depth_range: f32,
    depth_edge_threshold: f32,
    normal_edge_threshold: f32,
    highlight_strength: f32,
    shadow_strength: f32,
    enabled: u32,
    edge_light: vec3<f32>,
    palette: Palette,
}

@group(0) @binding(0) var scene_color: texture_2d<f32>;
@group(0) @binding(1) var scene_depth: texture_depth_2d;
@group(0) @binding(2) var scene_normals: texture_2d<f32>;
@group(0) @binding(3) var<uniform> style: PixelStyle;

const NEIGHBORS = array(vec2(-1, 0), vec2(0, -1), vec2(1, 0), vec2(0, 1));

fn surface_normal(pixel: vec2<i32>) -> vec3<f32> {
    return normalize(textureLoad(scene_normals, pixel, 0).xyz * 2.0 - 1.0);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let pixel = vec2<i32>(in.position.xy);
    let color = textureLoad(scene_color, pixel, 0);
    if style.enabled == 0u {
        return color;
    }

    let last_pixel = vec2<i32>(textureDimensions(scene_color)) - 1;
    let depth = textureLoad(scene_depth, pixel, 0);
    let normal = surface_normal(pixel);
    var highlight = 0.0;
    var shadow = 0.0;

    for (var index = 0u; index < 4u; index += 1u) {
        let offset = NEIGHBORS[index];
        let neighbor = clamp(pixel + offset, vec2(0), last_pixel);
        let neighbor_depth = textureLoad(scene_depth, neighbor, 0);

        // A cleared reverse-Z depth sample is background. Ink only its
        // immediate border, leaving the foreground silhouette intact.
        if depth == 0.0 {
            if neighbor_depth > 0.0 {
                return vec4(style.palette[INK_SWATCH].linear_rgb, color.a);
            }
            continue;
        }
        if neighbor_depth == 0.0 {
            if index < 2u {
                highlight = style.highlight_strength;
            }
            continue;
        }

        let opposite = clamp(pixel - offset, vec2(0), last_pixel);
        let opposite_depth = textureLoad(scene_depth, opposite, 0);
        // Orthographic reverse-Z is linear. Subtract the slope on the other
        // side to ignore depth change across a flat, tilted surface.
        let depth_step = (neighbor_depth - depth) * style.depth_range;
        let slope_change = (neighbor_depth - 2.0 * depth + opposite_depth) * style.depth_range;
        if depth_step > style.depth_edge_threshold &&
            (opposite_depth == 0.0 || slope_change > style.depth_edge_threshold) {
            shadow = style.shadow_strength;
        }

        let neighbor_normal = surface_normal(neighbor);
        let normal_change = 1.0 - dot(normal, neighbor_normal);
        let light_change = dot(normal - neighbor_normal, style.edge_light);
        if normal_change > style.normal_edge_threshold && abs(depth_step) <= style.depth_edge_threshold {
            if light_change > 0.15 {
                highlight = max(highlight, style.highlight_strength);
            } else if light_change < -0.15 {
                shadow = max(shadow, style.shadow_strength * 0.6);
            }
        }
    }

    if depth == 0.0 {
        return color;
    }
    return vec4(nearest_swatch(color.rgb, highlight - shadow, style.palette), color.a);
}

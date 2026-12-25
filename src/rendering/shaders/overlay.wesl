import super::descent::descent;
import super::entrance_ruins::foreground_dust;
import super::shock::shock;
import super::scene::{scene_color, scene_depth, style, view};
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import bevy_render::view::position_ndc_to_world;

// In front of the world and all effects: motes near the camera and the fall between floors.
@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let pixel = vec2<i32>(in.position.xy);
    let sample = shock(pixel, in.uv);
    let size = vec2<f32>(textureDimensions(scene_color));
    var color = sample.rgb;
    if style.ruins.w > 0.0 {
        let opacity = foreground_dust(pixel, size, style.ruins, view, style.guard_texels);
        color += max(style.palette[9].linear_rgb - color, vec3(0.0)) * opacity;
    }
    if style.shaft.x > 0.0 {
        let depth = textureLoad(scene_depth, pixel, 0);
        let ndc = vec3(in.uv * vec2(2.0, -2.0) + vec2(-1.0, 1.0), depth);
        let world = position_ndc_to_world(ndc, view.world_from_clip);
        color = descent(pixel, size, color, depth > 0.0 && world.z >= -8.1);
    }
    return vec4(color, sample.a);
}

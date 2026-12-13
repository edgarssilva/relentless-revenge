import bevy_render::view::position_ndc_to_world;
import super::scene::{style, view};
import super::palette::nearest_swatch;

fn shade_player_shadow(normal: vec3<f32>, uv: vec2<f32>, depth: f32, color: vec3<f32>) -> vec3<f32> {
    if style.player_shadow.w == 0.0 || depth == 0.0 || normal.z < 0.95 {
        return color;
    }

    let ndc = vec3(uv * vec2(2.0, -2.0) + vec2(-1.0, 1.0), depth);
    let surface = position_ndc_to_world(ndc, view.world_from_clip);
    if abs(surface.z - style.player_shadow.z) > 0.08 {
        return color;
    }

    let lift = style.player_shadow.w - 1.0;
    let away_from_light = -normalize(style.edge_light.xy);
    let lateral = vec2(-away_from_light.y, away_from_light.x);
    let from_feet = surface.xy - style.player_shadow.xy;
    let along = dot(from_feet, away_from_light);
    let across = dot(from_feet, lateral);
    let cast_ellipse = vec2((along - 2.2 - min(lift * 0.22, 3.0)) / 3.4, across / 1.75);
    let contact = lift < 0.5 && dot(from_feet, from_feet) < 1.55 * 1.55;

    if contact {
        let shaded = nearest_swatch(color, -0.08, style.palette);
        return nearest_swatch(shaded, -0.08, style.palette);
    }
    if dot(cast_ellipse, cast_ellipse) < 1.0 {
        return nearest_swatch(color, -0.08, style.palette);
    }
    return color;
}

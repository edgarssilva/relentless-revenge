// Ink and gray wash for the hero. Shadows are solid black shapes, midtones a
// blotchy wash, and only ice blue, skin and steel stay light.
const BLACK = vec3(0.0070, 0.0, 0.0097);
const SOOT = vec3(0.0203, 0.0242, 0.0437);
const SLATE = vec3(0.0685, 0.0865, 0.1301);
const ASH = vec3(0.2051, 0.2582, 0.3140);
const BONE = vec3(0.3613, 0.4125, 0.4342);
const PAPER = vec3(0.638, 0.738, 1.0);
const ICE = vec3(0.332, 0.468, 0.905);
const DEEP_ICE = vec3(0.122, 0.156, 0.270);

fn hash3(p: vec3<f32>) -> f32 { return fract(sin(dot(p, vec3(127.1, 311.7, 74.7))) * 43758.5453); }
fn noise3(p: vec3<f32>) -> f32 {
    let i = floor(p); let f = fract(p); let u = f * f * (3.0 - 2.0 * f);
    let a = mix(mix(hash3(i), hash3(i + vec3(1.0, 0.0, 0.0)), u.x), mix(hash3(i + vec3(0.0, 1.0, 0.0)), hash3(i + vec3(1.0, 1.0, 0.0)), u.x), u.y);
    let b = mix(mix(hash3(i + vec3(0.0, 0.0, 1.0)), hash3(i + vec3(1.0, 0.0, 1.0)), u.x), mix(hash3(i + vec3(0.0, 1.0, 1.0)), hash3(i + vec3(1.0, 1.0, 1.0)), u.x), u.y);
    return mix(a, b, u.z);
}

// Crisp like a loaded brush, with just enough softness to avoid jagged steps.
fn cut(edge: f32, value: f32) -> f32 {
    let w = clamp(fwidth(value) * 0.6, 0.004, 0.035);
    return smoothstep(edge - w, edge + w, value);
}

// local is the part's own space, so the wash sticks to the cloth as he moves.
fn ink(base: vec3<f32>, normal: vec3<f32>, view: vec3<f32>, light: vec3<f32>, local: vec3<f32>, open: f32) -> vec3<f32> {
    let blot = noise3(local * 1.7 + 3.0);
    let brush = noise3(local * vec3(6.5, 1.3, 6.5));          // long strokes down the cloth
    let bristle = noise3(local * vec3(17.0, 2.2, 17.0));
    // Raked from the upper left of the picture, so one side falls into black.
    let facing = dot(normal, light) - (1.0 - open) * 0.5;
    let lit = facing + (blot - 0.5) * 0.22 + (brush - 0.5) * 0.24;
    let dry = lit + (bristle - 0.5) * 0.30;
    let value = dot(base, vec3(0.2126, 0.7152, 0.0722));

    var shade = BLACK;
    var wash = SOOT;
    var light_tone = SLATE;
    var first = 0.34;   // where black ends
    var second = 0.66;  // where the light tone starts
    if base.r > 0.30 && base.g > 0.22 && base.b < base.r * 0.62 {         // skin
        shade = BLACK; wash = vec3(0.31, 0.19, 0.145); light_tone = vec3(0.60, 0.40, 0.30); first = 0.06; second = 0.42;
    } else if base.r > base.b * 1.7 {                                     // his one color
        shade = BLACK; wash = DEEP_ICE; light_tone = ICE; first = -0.02; second = 0.24;
        if value > 0.2 { shade = DEEP_ICE; wash = ICE; light_tone = PAPER; first = -0.3; }
    } else if value > 0.42 {                                              // steel and ice
        shade = ASH; wash = BONE; light_tone = PAPER; first = -0.20; second = 0.10;
    } else if value > 0.21 {                                              // wraps
        shade = BLACK; wash = SLATE; light_tone = BONE; first = -0.02; second = 0.30;
    } else if value > 0.028 {                                             // gray cloth
        shade = BLACK; wash = SOOT; light_tone = SLATE; first = 0.12; second = 0.44;
    }

    var color = mix(shade, wash, cut(first, lit));
    // Pigment gathers at the rim of a wash.
    color = mix(color, shade, 0.55 * cut(first, lit) * (1.0 - cut(first + 0.05, lit)));
    // Dry brush: the light tone breaks up into strokes before it fills in.
    color = mix(color, light_tone, cut(second, dry) * mix(0.70, 1.0, blot));

    // Inner pen lines: surfaces turning away from the camera, and hard folds.
    let turn = abs(dot(normal, view));
    let contour = 1.0 - cut(0.16 + 0.20 * brush, turn);
    let fold = smoothstep(0.55, 1.0, length(fwidth(normal)));
    return mix(color, BLACK, max(contour, fold * 0.9));
}

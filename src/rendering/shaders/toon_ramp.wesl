struct ToonRamp {
    shadow: vec4<f32>,
    midtone: vec4<f32>,
    highlight: vec4<f32>,
    stone: vec4<u32>,
    stone_rim: vec4<f32>,
    outline: u32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> ramp: ToonRamp;

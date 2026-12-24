struct ToonRamp {
    shadow: vec4<f32>,
    midtone: vec4<f32>,
    highlight: vec4<f32>,
    stone: vec4<u32>,
    stone_rim: vec4<f32>,
    wall: vec4<f32>,
    outline: u32,
    biome: u32,
    elite: u32,
    moss_threshold: f32,
    accent: vec4<f32>,
    patina: vec4<f32>,
    kiln: vec4<f32>,
    magma: vec4<f32>,
    baked: vec4<f32>,
    core: vec4<f32>,
    dagger: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> ramp: ToonRamp;

use bevy::{
    material::OpaqueRendererMethod,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use super::palette::ToonRamp;
use crate::manifest::floor::{EnemyPalette, EnemyRegion};

pub(crate) const KEY_LIGHT_POSITION: Vec3 = Vec3::new(2.0, -5.0, 8.0);

pub(crate) type ToonMaterial = ExtendedMaterial<StandardMaterial, ToonLighting>;

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub(crate) struct ToonLighting {
    made: Made,
    #[uniform(100)]
    shadow: Vec4,
    #[uniform(100)]
    midtone: Vec4,
    #[uniform(100)]
    highlight: Vec4,
    #[uniform(100)]
    stone: UVec4,
    #[uniform(100)]
    stone_rim: Vec4,
    // Darkest masonry swatch in RGB, local height of the top face in W.
    #[uniform(100)]
    wall: Vec4,
    #[uniform(100)]
    outline: u32,
    #[uniform(100)]
    biome: u32,
    #[uniform(100)]
    elite: u32,
    #[uniform(100)]
    moss_threshold: f32,
    #[uniform(100)]
    accent: Vec4,
    #[uniform(100)]
    patina: Vec4,
    // Copper glow and normalized reach of the Kiln.
    #[uniform(100)]
    kiln: Vec4,
    #[uniform(100)]
    magma: Vec4,
    #[uniform(100)]
    baked: Vec4,
    #[uniform(100)]
    core: Vec4,
    /// One of the two daggers: 1 red or 2 blue, his Rage, Revenge, how hard it swings.
    #[uniform(100)]
    pub(super) dagger: Vec4,
}

/// What a material was made as, to paint it again when a color changes.
#[derive(Clone, Copy, Debug)]
enum Made {
    Toon(ToonRamp),
    Actor(ToonRamp, ActorOutline),
    Enemy(ToonRamp, EnemyPalette, bool),
    Stone {
        seed: u32,
        edges: u32,
        tile_size: Vec2,
        region: EnemyPalette,
        age: u32,
        kiln_heat: f32,
    },
}

impl ToonLighting {
    pub(super) fn repaint(&mut self) {
        let dagger = self.dagger;
        *self = match self.made {
            Made::Toon(ramp) => toon_material(ramp),
            Made::Actor(ramp, outline) => actor_material(ramp, outline),
            Made::Enemy(ramp, palette, elite) => enemy_material(ramp, palette, elite),
            Made::Stone {
                seed,
                edges,
                tile_size,
                region,
                age,
                kiln_heat,
            } => aged_stone(seed, edges, tile_size, region, age, kiln_heat),
        }
        .extension;
        self.dagger = dagger;
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum ActorOutline {
    Player = 1,
    Enemy = 2,
}

impl MaterialExtension for ToonLighting {
    fn fragment_shader() -> ShaderRef {
        "embedded://isometric/rendering/shaders/toon.wesl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        "embedded://isometric/rendering/shaders/toon_prepass.wesl".into()
    }
}

pub(crate) fn toon_material(ramp: ToonRamp) -> ToonMaterial {
    let [shadow, midtone, highlight] = ramp.colors();
    ToonMaterial {
        base: StandardMaterial {
            opaque_render_method: OpaqueRendererMethod::Forward,
            ..default()
        },
        extension: ToonLighting {
            made: Made::Toon(ramp),
            shadow: shadow.extend(1.0),
            midtone: midtone.extend(1.0),
            highlight: highlight.extend(1.0),
            stone: UVec4::ZERO,
            stone_rim: Vec4::ZERO,
            wall: Vec4::ZERO,
            outline: 3,
            biome: 0,
            elite: 0,
            moss_threshold: 0.0,
            accent: Vec4::ZERO,
            patina: Vec4::ZERO,
            kiln: Vec4::ZERO,
            magma: Vec4::ZERO,
            baked: Vec4::ZERO,
            core: Vec4::ZERO,
            dagger: Vec4::ZERO,
        },
    }
}

// Grow over four descents, then hold the last look if a region is extended.
// A lower positive threshold spreads moss. Zero disables it in dry regions.
// Patina stores the color and coverage of damp stone, embers or violet veins.
fn stone_weathering(region: EnemyPalette, age: u32) -> (f32, Vec4) {
    let t = age.min(4) as f32 / 4.0;
    let tide = ToonRamp::Tide.colors()[1];
    match region {
        EnemyPalette::Keep => (0.925 + 0.10 * (1.0 - t), tide.extend(0.15 * t)),
        EnemyPalette::Choir => (0.925 - 0.055 * t, tide.extend(0.20 + 0.12 * t)),
        EnemyPalette::Kiln => (0.0, ToonRamp::Amber.colors()[0].extend(0.12 + 0.085 * t)),
        EnemyPalette::Garden => (0.0, ToonRamp::Moss.colors()[0].extend(t)),
        EnemyPalette::Crypt => (0.0, ToonRamp::Cobalt.colors()[0].extend(t)),
        EnemyPalette::Cathedral => (0.0, ToonRamp::Rust.colors()[0].extend(t)),
        EnemyPalette::Crown => {
            // Thresholds for the clustered noise field. The last floor covers every brick.
            let reach = [0.26, 0.40, 0.51, 0.65, 1.0][age.min(4) as usize];
            (0.0, ToonRamp::Violet.colors()[0].extend(reach))
        }
    }
}

pub(crate) fn stone_material(
    seed: u32,
    edges: u32,
    tile_size: Vec2,
    region: Option<&EnemyRegion>,
    floor: u32,
    kiln_heat: f32,
) -> ToonMaterial {
    let (palette, age) = region.map_or((EnemyPalette::Keep, 0), |r| {
        (r.palette, floor.saturating_sub(r.start))
    });
    aged_stone(seed, edges, tile_size, palette, age, kiln_heat)
}

fn aged_stone(
    seed: u32,
    edges: u32,
    tile_size: Vec2,
    palette: EnemyPalette,
    age: u32,
    kiln_heat: f32,
) -> ToonMaterial {
    let ramp = ToonRamp::Slate;
    let mut material = toon_material(ramp);
    material.extension.made = Made::Stone {
        seed,
        edges,
        tile_size,
        region: palette,
        age,
        kiln_heat,
    };
    material.extension.outline = 0;
    material.extension.stone = UVec4::new(1, seed, edges, tile_size.x.to_bits());
    material.extension.wall = ramp.stone_recess().extend(tile_size.y * 0.5);
    material.extension.stone_rim = ramp.stone_rim().extend(1.0);
    material.extension.accent = ToonRamp::Moss.colors()[0].extend(1.0);
    let (moss_threshold, patina) = stone_weathering(palette, age);
    material.extension.moss_threshold = moss_threshold;
    material.extension.patina = patina;
    material.extension.kiln = ToonRamp::ember().extend(kiln_heat);
    material.extension.magma = ToonRamp::Amber.colors()[1].extend(1.0);
    material.extension.baked = ToonRamp::Rust.colors()[0].extend(1.0);
    material.extension.core = ToonRamp::molten_gold().extend(1.0);
    if palette == EnemyPalette::Garden {
        material.extension.stone.x = 6;
        material.extension.accent = ToonRamp::Moss.colors()[1].extend(1.0);
        material.extension.stone_rim = ToonRamp::Moss.colors()[0].extend(1.0);
        material.extension.wall = ToonRamp::Moss.stone_recess().extend(tile_size.y * 0.5);
    } else if palette == EnemyPalette::Crypt {
        material.extension.stone.x = 5;
        material.extension.accent = ToonRamp::Ice.colors()[1].extend(1.0);
        material.extension.stone_rim = ToonRamp::Slate.colors()[2].extend(1.0);
        material.extension.wall = ToonRamp::Tide.stone_recess().extend(tile_size.y * 0.5);
    } else if palette == EnemyPalette::Cathedral {
        material.extension.stone.x = 4;
        material.extension.baked = ToonRamp::Cobalt.colors()[1].extend(1.0);
        material.extension.accent = ToonRamp::Crimson.colors()[0].extend(1.0);
        material.extension.stone_rim = ToonRamp::Slate.colors()[2].extend(1.0);
        material.extension.wall = ToonRamp::Crimson.stone_recess().extend(tile_size.y * 0.5);
    } else if palette == EnemyPalette::Crown {
        material.extension.stone.x = 3;
        material.extension.accent = ToonRamp::Ice.colors()[0].extend(1.0);
        material.extension.stone_rim = ToonRamp::Violet.colors()[1].extend(1.0);
        material.extension.wall = ToonRamp::Violet.stone_recess().extend(tile_size.y * 0.5);
    }
    material
}

pub(crate) fn actor_material(ramp: ToonRamp, outline: ActorOutline) -> ToonMaterial {
    let mut material = toon_material(ramp);
    material.extension.made = Made::Actor(ramp, outline);
    material.extension.outline = outline as u32;
    material
}

pub(crate) fn dagger_material(red: bool) -> ToonMaterial {
    let mut material = actor_material(ToonRamp::Charcoal, ActorOutline::Player);
    material.extension.dagger.x = if red { 1. } else { 2. };
    material
}

pub(crate) fn enemy_material(
    ramp: ToonRamp,
    palette: EnemyPalette,
    elite: bool,
) -> ToonMaterial {
    use crate::manifest::floor::EnemyPalette::*;
    use ToonRamp::*;

    // Preserve faces, teeth, pupils and claws across variants. Only the shell,
    // skin, wings or cap receive a biome treatment.
    if !matches!(ramp, Rust | Slate | Violet | Moss) {
        return actor_material(ramp, ActorOutline::Enemy);
    }
    let (body, biome, accent) = match palette {
        Keep => (ramp, 0, ramp),
        Choir => (Tide, 1, Tide),
        Kiln => (Charcoal, 2, Amber),
        Crown => (Violet, 3, CrimsonEdge),
        Cathedral => (Crimson, 4, Ivory),
        Crypt => (Cobalt, 5, Ice),
        Garden => (Moss, 6, Amber),
    };
    let mut material = actor_material(body, ActorOutline::Enemy);
    material.extension.made = Made::Enemy(ramp, palette, elite);
    material.extension.biome = biome;
    material.extension.elite = u32::from(elite);
    material.extension.accent = accent.colors()[2].extend(1.0);
    material
}

#[cfg(test)]
mod ground_tests {
    use super::*;

    #[test]
    fn crown_reaches_every_brick_by_the_fifth_floor() {
        let reach = |age| stone_weathering(EnemyPalette::Crown, age).1.w;
        assert!(reach(0) > 0.0);
        for age in 1..=4 {
            assert!(reach(age) > reach(age - 1));
        }
        assert_eq!(reach(4), 1.0);
    }

    #[test]
    fn moisture_builds_toward_the_choir_and_drains_in_the_kiln() {
        use EnemyPalette::*;
        let (threshold, tint) = stone_weathering(Keep, 0);
        assert_eq!((threshold, tint.w), (1.025, 0.0));
        let mut previous = (threshold, tint.w);
        for region in [Keep, Choir] {
            for age in 0..=4 {
                let (threshold, tint) = stone_weathering(region, age);
                assert!(threshold > 0.0 && threshold <= previous.0);
                assert!(tint.w >= previous.1);
                previous = (threshold, tint.w);
            }
        }
        for region in [Kiln, Crown, Cathedral, Crypt, Garden] {
            assert_eq!(stone_weathering(region, 0).0, 0.0);
            assert!(stone_weathering(region, 4).1.w > stone_weathering(region, 0).1.w);
            assert_eq!(stone_weathering(region, 4), stone_weathering(region, 100));
        }
    }
}

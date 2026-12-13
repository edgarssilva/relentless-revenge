use std::ops::RangeInclusive;

use bevy::{
    color::Oklaba,
    math::{UVec2, Vec3},
    prelude::Color,
    render::render_resource::ShaderType,
};

pub(super) const PALETTE_SIZE: usize = 48;

// The backdrop is followed by the slate, rust, moss, violet, crimson, cobalt, tide and amber ramps.
const SWATCHES: [u32; PALETTE_SIZE] = [
    0x140019, 0x21182e, 0x35283f, 0x504057, 0x272b3b, 0x383e50, 0x4a5365, 0x626e80, 0x7d8b98,
    0xa2acb0, 0xd5d3bf, 0x3c2734, 0x59333b, 0x774547, 0x985853, 0xb7765e, 0xd69e79, 0x213525,
    0x344c31, 0x456843, 0x578655, 0x72a45d, 0x95bd73, 0xc3cf8b, 0x34284f, 0x523772, 0x8055ad,
    0xb989e6, 0x541522, 0x9c2633, 0xea3b42, 0xff7770, 0x202c59, 0x293f7e, 0x3f5cb3, 0x5d7ee0,
    0x9cb6f4, 0xd1dfff, 0x102637, 0x195159, 0x287a78, 0x52af9f, 0x93dfbf, 0x4b2720, 0x99421e,
    0xe47c29, 0xffb343, 0xffe6a2,
];

#[derive(Clone, Copy)]
pub(crate) enum ToonRamp {
    Slate,
    Rust,
    Moss,
    Charcoal,
    Skin,
    Ivory,
    Violet,
    Crimson,
    CrimsonEdge,
    Cobalt,
    Ice,
    Tide,
    Amber,
}

impl ToonRamp {
    fn swatches(self) -> RangeInclusive<usize> {
        match self {
            Self::Slate | Self::Charcoal | Self::Ivory => 4..=10,
            Self::Rust | Self::Skin => 11..=16,
            Self::Moss => 17..=23,
            Self::Violet => 24..=27,
            Self::Crimson | Self::CrimsonEdge => 28..=31,
            Self::Tide => 38..=42,
            Self::Amber => 43..=47,
            Self::Cobalt | Self::Ice => 32..=37,
        }
    }

    pub(super) fn colors(self) -> [Vec3; 3] {
        let first = *self.swatches().start();
        let bands = match self {
            Self::Slate | Self::Rust | Self::Violet | Self::Crimson | Self::Cobalt => [1, 2, 3],
            Self::CrimsonEdge => [2, 3, 3],
            Self::Ice => [3, 4, 5],
            Self::Tide | Self::Amber => [0, 2, 4],
            Self::Moss => [1, 3, 5],
            Self::Charcoal => [0, 1, 2],
            Self::Skin => [2, 4, 5],
            Self::Ivory => [3, 5, 6],
        };
        bands.map(|band| linear_swatch(first + band))
    }

    pub(super) fn ember() -> Vec3 {
        linear_swatch(ToonRamp::Amber.swatches().start() + 1)
    }

    pub(super) fn molten_gold() -> Vec3 {
        linear_swatch(ToonRamp::Amber.swatches().start() + 3)
    }

    pub(super) fn stone_recess(self) -> Vec3 {
        linear_swatch(*self.swatches().start())
    }

    pub(super) fn stone_rim(self) -> Vec3 {
        let swatches = self.swatches();
        linear_swatch((swatches.start() + 4).min(*swatches.end()))
    }
}

fn linear_swatch(index: usize) -> Vec3 {
    let [_, red, green, blue] = SWATCHES[index].to_be_bytes();
    let linear = Color::srgb_u8(red, green, blue).to_linear();
    Vec3::new(linear.red, linear.green, linear.blue)
}

#[derive(Clone, Copy, ShaderType)]
pub(super) struct PaletteSwatch {
    pub linear_rgb: Vec3,
    pub oklab: Vec3,
    pub neighbors: UVec2,
    pub lookup: u32,
}

pub(super) fn prepare_palette() -> [PaletteSwatch; PALETTE_SIZE] {
    // Pack the 128-entry sRGB lookup into four bytes per swatch. Verify hits
    // in the shader so arbitrary blended colors can safely share a bucket.
    let mut lookup = [0u32; PALETTE_SIZE];
    for (index, color) in SWATCHES.iter().enumerate() {
        let [_, r, g, b] = color.to_be_bytes();
        let key = (r as usize + 4 * g as usize + 9 * b as usize) % 128;
        lookup[key / 4] |= (index as u32) << (8 * (key % 4));
    }
    std::array::from_fn(|index| {
        let linear = linear_swatch(index);
        let lab = Oklaba::from(bevy::color::LinearRgba::new(
            linear.x, linear.y, linear.z, 1.0,
        ));
        let ramp_bounds = [
            ToonRamp::Slate,
            ToonRamp::Rust,
            ToonRamp::Moss,
            ToonRamp::Violet,
            ToonRamp::Crimson,
            ToonRamp::Cobalt,
            ToonRamp::Tide,
            ToonRamp::Amber,
        ]
        .into_iter()
        .map(ToonRamp::swatches)
        .find(|range| range.contains(&index))
        .map_or(UVec2::splat(index as u32), |range| {
            UVec2::new(*range.start() as u32, *range.end() as u32)
        });

        PaletteSwatch {
            linear_rgb: linear,
            oklab: Vec3::new(lab.lightness, lab.a, lab.b),
            neighbors: UVec2::new(
                (index as u32).saturating_sub(1).max(ramp_bounds.x),
                (index as u32 + 1).min(ramp_bounds.y),
            ),
            lookup: lookup[index],
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authored_colors_have_unique_lookup_slots_and_adjacent_steps() {
        let palette = prepare_palette();
        for (i, color) in SWATCHES.iter().enumerate() {
            let [_, r, g, b] = color.to_be_bytes();
            let key = (r as usize + 4 * g as usize + 9 * b as usize) % 128;
            assert_eq!((palette[key / 4].lookup >> (8 * (key % 4))) & 255, i as u32);
            let steps = palette[i].neighbors;
            assert!((i.saturating_sub(1)..=i).contains(&(steps.x as usize)));
            assert!((i..=i + 1).contains(&(steps.y as usize)));
        }
        assert_eq!(palette[10].neighbors.y, 10);
        assert_eq!(palette[11].neighbors.x, 11);
    }
}

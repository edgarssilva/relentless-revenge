use std::ops::RangeInclusive;

use bevy::{
    color::Oklaba,
    math::{UVec2, Vec3},
    prelude::Color,
    render::render_resource::ShaderType,
};

pub(super) const PALETTE_SIZE: usize = 39;

// The backdrop is followed by the slate, rust, moss, violet, crimson, and earth ramps.
const SWATCHES: [u32; PALETTE_SIZE] = [
    0x140019, 0x21182e, 0x35283f, 0x504057, 0x272b3b, 0x383e50, 0x4a5365, 0x626e80, 0x7d8b98,
    0xa2acb0, 0xd5d3bf, 0x3c2734, 0x59333b, 0x774547, 0x985853, 0xb7765e, 0xd69e79, 0x213525,
    0x344c31, 0x456843, 0x578655, 0x72a45d, 0x95bd73, 0xc3cf8b, 0x34284f, 0x523772, 0x8055ad,
    0xb989e6, 0x541522, 0x9c2633, 0xea3b42, 0xff7770, 0x33211e, 0x513228, 0x72482f, 0x996c42,
    0xbf9055, 0xe2b778, 0xffd69a,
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
    Ochre,
    Leather,
    Hair,
    Plum,
}

impl ToonRamp {
    fn swatches(self) -> RangeInclusive<usize> {
        match self {
            Self::Slate | Self::Charcoal | Self::Ivory => 4..=10,
            Self::Rust | Self::Skin => 11..=16,
            Self::Moss => 17..=23,
            Self::Violet | Self::Plum => 24..=27,
            Self::Crimson | Self::CrimsonEdge => 28..=31,
            Self::Ochre | Self::Leather | Self::Hair => 32..=38,
        }
    }

    pub(super) fn colors(self) -> [Vec3; 3] {
        let first = *self.swatches().start();
        let bands = match self {
            Self::Slate | Self::Rust | Self::Violet | Self::Crimson | Self::Leather => [1, 2, 3],
            Self::CrimsonEdge => [2, 3, 3],
            Self::Ochre => [3, 4, 5],
            Self::Moss => [1, 3, 5],
            Self::Charcoal | Self::Hair | Self::Plum => [0, 1, 2],
            Self::Skin => [2, 4, 5],
            Self::Ivory => [3, 5, 6],
        };
        bands.map(|band| linear_swatch(first + band))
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
    pub ramp_bounds: UVec2,
}

pub(super) fn prepare_palette() -> [PaletteSwatch; PALETTE_SIZE] {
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
            ToonRamp::Ochre,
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
            ramp_bounds,
        }
    })
}

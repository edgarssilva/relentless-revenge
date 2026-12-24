use std::ops::RangeInclusive;

use bevy::{
    color::Oklaba,
    math::{UVec2, Vec3},
    render::render_resource::ShaderType,
};

use crate::colors::{colors, lookup_slot, Paint};

pub(super) const PALETTE_SIZE: usize = 68;

#[derive(Clone, Copy, Debug)]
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
    /// Its place in the palette, see `Palette::swatches`.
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
        let paints = &colors().materials;
        match self {
            Self::Slate => paints.slate,
            Self::Rust => paints.rust,
            Self::Moss => paints.moss,
            Self::Charcoal => paints.charcoal,
            Self::Skin => paints.skin,
            Self::Ivory => paints.ivory,
            Self::Violet => paints.violet,
            Self::Crimson => paints.crimson,
            Self::CrimsonEdge => paints.warning,
            Self::Cobalt => paints.cobalt,
            Self::Ice => paints.ice,
            Self::Tide => paints.tide,
            Self::Amber => paints.amber,
        }
        .map(Paint::linear)
    }

    pub(super) fn ember() -> Vec3 {
        colors().palette.amber[1].linear()
    }

    pub(super) fn molten_gold() -> Vec3 {
        colors().palette.amber[3].linear()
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
    let mut swatches = colors().palette.swatches();
    swatches.nth(index).unwrap().linear()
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
    for (index, color) in colors().palette.swatches().enumerate() {
        let key = lookup_slot(color);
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
        assert_eq!(colors().palette.swatches().count(), PALETTE_SIZE);
        for (i, color) in colors().palette.swatches().enumerate() {
            let key = lookup_slot(color);
            assert_eq!((palette[key / 4].lookup >> (8 * (key % 4))) & 255, i as u32);
            let steps = palette[i].neighbors;
            assert!((i.saturating_sub(1)..=i).contains(&(steps.x as usize)));
            assert!((i..=i + 1).contains(&(steps.y as usize)));
        }
        assert_eq!(palette[10].neighbors.y, 10);
        assert_eq!(palette[11].neighbors.x, 11);
    }
}

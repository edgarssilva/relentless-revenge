pub mod world_z {
    pub const MAP: f32 = -0.01;
    pub const PLAYER: f32 = 7.5;
    pub const ENEMY: f32 = 38.0;
    pub const FLOATING_TEXT: f32 = 500.0;
    pub const DEBUG_GRID: f32 = MAP + 0.002;
    /// Rings and warnings that lie on the floor. Shallow water stands 0.56 high, see liquid.wesl.
    pub const GROUND_MARK: f32 = MAP + 0.65;
}

pub mod local_z {
    pub const SHADOW: f32 = -0.5;
    pub const PLAYER_MELEE_ATTACK: f32 = 10.0;
}

/// What covers what in the picture, from the back to the front:
///
/// 1. The world: stone, creatures, the hero, and the soft shadows under them.
/// 2. The surface pass (`post_processing.wesl`): palette, outlines, depths, water, portal, light.
/// 3. Effects, in the order below. Creatures and walls in front of them still hide them.
/// 4. The overlay pass (`overlay.wesl`): motes in the air and the fall between floors.
/// 5. The canvas: mist around the screen, hit sparks, then health bars, HUD and menus.
///
/// Every see-through material gives one of these as its `depth_bias`, so the order never
/// depends on where he stands. The steps are larger than any distance in the world.
pub mod effect_order {
    pub const GROUND_RING: f32 = 10_000.0;
    pub const DASH_SMOKE: f32 = 20_000.0;
    pub const BLADE_SMEAR: f32 = 30_000.0;
    pub const CUT: f32 = 40_000.0;
    pub const BLADE_BITS: f32 = 50_000.0;
}

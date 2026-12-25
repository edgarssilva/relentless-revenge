//! The shape a cut draws in the air. One smooth sweep that starts thin where the blade was,
//! opens into a disc over everything the cut can hit, and ends at the blade again.
use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::daggers::Slice;
use crate::attack::dagger_outline;

/// How long it stays in the air.
pub(super) const LIFE: f32 = 0.3;
/// The first part of the sweep is this much older than the last, so it falls apart from there
/// around to the blade.
const TAIL: f32 = 0.18;
/// Small enough that no corner shows on the pixel grid.
const STEP: f32 = 0.05;
/// The third cut starts at his sides, wherever the blades are, so both halves close the disc.
const SIDES: f32 = 1.85;
/// And they run past each other there, each to a point like a brush.
const CROSS: f32 = 0.6;

/// Where a point of the blade is around him: angle from straight ahead, how far, how high.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spot {
    pub turn: f32,
    pub far: f32,
    pub high: f32,
}

impl Spot {
    pub fn new(from_middle: Vec3, ahead: Vec2) -> Self {
        let flat = from_middle.truncate();
        Self {
            turn: ahead.angle_to(flat),
            far: flat.length(),
            high: from_middle.z,
        }
    }
}

pub(super) struct Cut {
    /// The hit area, as in `DaggerSwing`.
    size: Vec2,
    pub ahead: Vec2,
    /// One when it turns to his left, minus one to his right.
    way: f32,
    from: Spot,
    to: Spot,
    pub both: bool,
    pub age: f32,
}

fn smooth(from: f32, to: f32, value: f32) -> f32 {
    let t = ((value - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// How far the hit area reaches from him. Its corners are rounded off.
fn reach(size: Vec2, turn: f32) -> f32 {
    let hull = dagger_outline(size).map(|p| p + Vec2::X * size.x * 0.5);
    let edge = |turn: f32| {
        let way = Vec2::from_angle(turn.clamp(-1.5, 1.5));
        (0..hull.len())
            .filter_map(|n| {
                let (a, b) = (hull[n], hull[(n + 1) % hull.len()]);
                let out = -(b - a).perp();
                let along = out.dot(way);
                (along > 0.001).then(|| out.dot(a) / along)
            })
            .fold(f32::MAX, f32::min)
    };
    (-4..=4).map(|n| edge(turn + n as f32 * 0.09)).sum::<f32>() / 9.
}

impl Cut {
    pub fn new(size: Vec2, ahead: Vec2, left: bool, mut from: Spot, both: bool) -> Self {
        let way = if left { 1. } else { -1. };
        from.turn *= way;
        if both {
            from.turn = from.turn.min(-SIDES);
        }
        let to = Spot { turn: if both { CROSS } else { from.turn }, ..from };
        Self { size, ahead, way, from, to, both, age: 0. }
    }

    /// The blade got further. It never goes back, that is no part of the cut.
    pub fn follow(&mut self, tip: Spot) {
        let turn = tip.turn * self.way;
        if turn - self.from.turn < 4.5 {
            self.to = Spot { turn: turn.max(self.to.turn), ..tip };
        }
    }

    pub fn gone(&self) -> bool {
        self.age >= LIFE
    }

    /// Oldest first. `middle` is where he is now, the hit area moves along with him too.
    pub fn slices(&self, middle: Vec3) -> Vec<Slice> {
        let long = self.to.turn - self.from.turn;
        if long < 0.1 {
            return Vec::new();
        }
        let steps = (long / STEP).ceil() as usize;
        (0..=steps)
            .map(|n| {
                let t = n as f32 / steps as f32;
                let turn = self.way * (self.from.turn + long * t);
                let own = self.from.far.lerp(self.to.far, smooth(0., 1., t));
                let hit = reach(self.size, turn);
                // The larger of the two, without a corner where they meet.
                let far = 0.5 * (own + hit + ((own - hit).powi(2) + 12.).sqrt());
                // Open like a disc where it hits, a thin trail behind him.
                let disc = 1. - smooth(0.62 * FRAC_PI_2, 1.25 * FRAC_PI_2, turn.abs());
                let mut inner = 0.97_f32.lerp(0.84.lerp(0.2, disc), smooth(0., 0.3, t));
                if self.both {
                    inner = inner.lerp(0.97, smooth(-0.35 * CROSS, CROSS, turn * self.way));
                }
                let high = self.to.high.lerp(self.from.high, (1. - t).powi(2));
                let way = Vec2::from_angle(turn).rotate(self.ahead) * far;
                Slice {
                    root: middle + (way * inner).extend(high * 0.7.lerp(1., inner)),
                    tip: middle + way.extend(high),
                    age: self.age + TAIL * (1. - t),
                    inner,
                    turn: Some(turn),
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::combat::{PlayerCombat, RunUpgrade, StrikePattern};

    fn first(size: Vec2) -> Cut {
        let mut cut = Cut::new(size, Vec2::X, true, Spot { turn: -2.18, far: 10., high: 14.7 }, false);
        cut.follow(Spot { turn: 0.31, far: 17.9, high: 5.9 });
        cut.follow(Spot { turn: 1.03, far: 18.1, high: 4.5 });
        cut
    }

    #[test]
    fn a_cut_shows_the_reach_it_has_also_with_upgrades() {
        let mut combat = PlayerCombat::default();
        for upgrade in [None, Some(RunUpgrade::LongBlades), Some(RunUpgrade::Cleave)] {
            if let Some(upgrade) = upgrade {
                combat.grant(upgrade);
            }
            for step in combat.steps() {
                let StrikePattern::Forward { size } = step.pattern else { continue };
                for slice in first(size).slices(Vec3::ZERO) {
                    let (turn, far) = (slice.turn.unwrap(), slice.tip.truncate().length());
                    // Never shorter than what it hits, and straight ahead not much longer.
                    assert!(far >= reach(size, turn));
                    if turn.abs() < 0.3 {
                        assert!((far - size.x).abs() < 3., "{far} for {size}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_line_has_no_dents_and_ends_at_the_blade() {
        let slices = first(Vec2::new(24., 28.)).slices(Vec3::ZERO);
        let far: Vec<_> = slices.iter().map(|s| s.tip.truncate().length()).collect();
        for three in far.windows(3) {
            assert!((three[0] - 2. * three[1] + three[2]).abs() < 0.3, "{three:?}");
        }
        let end = slices.last().unwrap();
        assert!((end.turn.unwrap() - 1.03).abs() < 0.001 && (end.tip.z - 4.5).abs() < 0.001);
        assert!(slices[0].tip.z > 14. && slices[0].inner > 0.9);
    }

    #[test]
    fn both_blades_close_the_disc_in_front_of_him() {
        for (left, start, end) in [(true, -1.33, -0.42), (false, 1.4, 0.02)] {
            let mut cut = Cut::new(Vec2::new(26., 32.), Vec2::X, left, Spot { turn: start, far: 11., high: 5. }, true);
            cut.follow(Spot { turn: end, far: 19.5, high: 1. });
            let slices = cut.slices(Vec3::ZERO);
            assert!(slices[0].turn.unwrap().abs() > 1.8);
            // Past the middle, in the direction it turns.
            let past = slices.last().unwrap().turn.unwrap();
            assert!(if left { past > 0.3 } else { past < -0.3 });
        }
    }
}

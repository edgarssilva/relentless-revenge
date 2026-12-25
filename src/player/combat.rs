use bevy::prelude::*;

use crate::stats::Blade;

// Authored clip frames for the active swing and recovery, shared by the
// hero's animation and the procedural blade trail.
pub(crate) const DAGGER_POSES: &[f32] = &[20., 23., 28., 31., 40., 52., 57.];

#[derive(Clone, Copy)]
pub(crate) enum StrikePattern {
    Forward { size: Vec2 },
    Flip { radius: f32 },
}

#[derive(Clone, Copy)]
pub(crate) struct ComboStep {
    pub windup: f32,
    pub active: f32,
    pub recovery: f32,
    pub pattern: StrikePattern,
    pub lunge: f32,
    pub damage_scale: f32,
}

impl ComboStep {
    pub const OPENING: Self = Self {
        windup: 0.16,
        active: 0.20,
        recovery: 0.12,
        pattern: StrikePattern::Forward {
            size: Vec2::new(24.0, 28.0),
        },
        lunge: 8.0,
        damage_scale: 1.0,
    };
}

const BASE_COMBO: [ComboStep; 3] = [
    ComboStep::OPENING,
    ComboStep {
        windup: 0.14,
        ..ComboStep::OPENING
    },
    ComboStep {
        pattern: StrikePattern::Forward {
            size: Vec2::new(26.0, 32.0),
        },
        lunge: 10.0,
        windup: 0.18,
        recovery: 0.14,
        ..ComboStep::OPENING
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RunUpgrade {
    FlipFinisher,
    DamagingDash,
    ChainHook,
    LongBlades,
    QuickHands,
    BloodPrice,
    Ambush,
    Cleave,
    Backblast,
    SplitBell,
    LooseSpring,
    EchoingSteel,
    HeavyLanding,
    SmokeForm,
    LiveSmoke,
    BellChoir,
    NeedleDance,
    LastRage,
    Thundercloud,
    EyeOfTheStorm,
}

impl RunUpgrade {
    /// Moves that come with a level, and which one.
    pub const LEARNED: [(i32, Self); 2] = [
        (3, Self::SmokeForm),
        (PlayerCombat::FINISHER_LEVEL, Self::FlipFinisher),
    ];

    /// Two powers grown into one. An elite drops it once he has both, and both stay.
    pub const EVOLUTIONS: [Self; 5] = [
        Self::BellChoir,
        Self::NeedleDance,
        Self::LastRage,
        Self::Thundercloud,
        Self::EyeOfTheStorm,
    ];

    /// It does nothing without these. For an evolution they are its two parts.
    pub fn needs(self) -> &'static [Self] {
        match self {
            Self::HeavyLanding => &[Self::FlipFinisher],
            Self::LiveSmoke => &[Self::SmokeForm],
            Self::BellChoir => &[Self::Backblast, Self::SplitBell],
            Self::NeedleDance => &[Self::Ambush, Self::LooseSpring],
            Self::LastRage => &[Self::BloodPrice, Self::QuickHands],
            Self::Thundercloud => &[Self::Cleave, Self::LiveSmoke],
            Self::EyeOfTheStorm => &[Self::HeavyLanding, Self::FlipFinisher],
            _ => &[],
        }
    }

    /// Its name, and what it does in one short line.
    pub fn words(self) -> (&'static str, &'static str) {
        match self {
            Self::FlipFinisher => ("Flip", "Hold attack, let go to land with lightning"),
            Self::DamagingDash => ("Damaging Dash", "Your dash hits everyone you cross"),
            Self::ChainHook => ("Chain Hook", "Attack after a dash to pull them in"),
            Self::LongBlades => ("Long Blades", "Both blades reach 40% further"),
            Self::QuickHands => ("Quick Hands", "You cut faster"),
            Self::BloodPrice => ("Blood Price", "40% more damage below half health"),
            Self::Ambush => ("Ambush", "The first hit after a dash is doubled"),
            Self::Cleave => ("Cleave", "Your third cut is wider"),
            Self::Backblast => ("Backblast", "Your dash leaves a burst behind"),
            Self::SplitBell => ("Split Bell", "Enemies your blades kill explode"),
            Self::LooseSpring => ("Loose Spring", "You can dash twice"),
            Self::EchoingSteel => ("Echoing Steel", "Your third cut hits again at half"),
            Self::HeavyLanding => ("Heavy Landing", "The flip pulls enemies in"),
            Self::SmokeForm => ("Smoke", "Right click and nothing can touch you"),
            Self::LiveSmoke => ("Live Smoke", "Your smoke shocks whoever you touch"),
            Self::BellChoir => ("Bell Choir", "Bursts that kill set off more bursts"),
            Self::NeedleDance => ("Needle Dance", "A kill after a dash readies the next one"),
            Self::LastRage => ("Last Rage", "Below half health every cut hits twice"),
            Self::Thundercloud => ("Thundercloud", "Your first cut in smoke strikes everyone near"),
            Self::EyeOfTheStorm => ("Eye of the Storm", "Lightning keeps striking where you flip"),
        }
    }

    pub fn name(self) -> &'static str {
        self.words().0
    }

    /// Red moves, grabs and leaves things behind. Blue strikes and jumps between enemies.
    pub fn blade(self) -> Blade {
        match self {
            Self::Backblast | Self::ChainHook | Self::Ambush | Self::BloodPrice | Self::SmokeForm => {
                Blade::Red
            },
            Self::SplitBell | Self::DamagingDash | Self::LooseSpring | Self::QuickHands | Self::LiveSmoke | Self::FlipFinisher => {
                Blade::Blue
            }
            Self::HeavyLanding
            | Self::EchoingSteel
            | Self::Cleave
            | Self::LongBlades
            | Self::BellChoir
            | Self::NeedleDance
            | Self::LastRage
            | Self::Thundercloud
            | Self::EyeOfTheStorm => Blade::Both,
        }
    }
}

#[derive(Component)]
pub(crate) struct PlayerCombat {
    upgrades: Vec<RunUpgrade>,
    steps: Vec<ComboStep>,
}

impl Default for PlayerCombat {
    fn default() -> Self {
        Self {
            upgrades: Vec::new(),
            steps: BASE_COMBO.to_vec(),
        }
    }
}

impl PlayerCombat {
    pub const FINISHER_LEVEL: i32 = 6;
    /// Where the flip sits in `steps`, after the three cuts.
    pub const FLIP: usize = BASE_COMBO.len();

    pub fn has_finisher(&self) -> bool {
        self.upgrades.contains(&RunUpgrade::FlipFinisher)
    }

    pub fn has_damaging_dash(&self) -> bool {
        self.upgrades.contains(&RunUpgrade::DamagingDash)
    }

    pub fn has(&self, upgrade: RunUpgrade) -> bool {
        self.upgrades.contains(&upgrade)
    }

    /// In the order he stole them.
    pub fn upgrades(&self) -> &[RunUpgrade] {
        &self.upgrades
    }

    /// What this one would complete, together with something he has.
    pub fn completes(&self, part: RunUpgrade) -> Option<RunUpgrade> {
        RunUpgrade::EVOLUTIONS.into_iter().find(|&power| {
            let parts = power.needs();
            !self.has(part)
                && parts.contains(&part)
                && parts.iter().all(|&other| other == part || self.has(other))
        })
    }

    /// For the lists: an evolution stands there instead of its two parts.
    pub fn shown(&self) -> impl Iterator<Item = RunUpgrade> + '_ {
        self.upgrades.iter().copied().filter(|part| {
            !RunUpgrade::EVOLUTIONS
                .iter()
                .any(|&power| self.has(power) && power.needs().contains(part))
        })
    }

    pub fn steps(&self) -> &[ComboStep] {
        &self.steps
    }

    pub fn grant(&mut self, upgrade: RunUpgrade) {
        if self.upgrades.contains(&upgrade) {
            return;
        }

        self.upgrades.push(upgrade);
        match upgrade {
            RunUpgrade::FlipFinisher => self.steps.push(ComboStep {
                windup: 0.48,
                active: 0.20,
                recovery: 0.12,
                pattern: StrikePattern::Flip { radius: 25.0 },
                lunge: 0.0,
                damage_scale: 1.4,
            }),
            RunUpgrade::LongBlades => {
                for step in &mut self.steps {
                    if let StrikePattern::Forward { size } = &mut step.pattern {
                        size.x *= 1.4;
                    }
                }
            }
            RunUpgrade::QuickHands => {
                for step in &mut self.steps {
                    if matches!(step.pattern, StrikePattern::Forward { .. }) {
                        step.windup *= 0.7;
                        step.recovery *= 0.7;
                    }
                }
            }
            RunUpgrade::Cleave => {
                if let StrikePattern::Forward { size } = &mut self.steps[2].pattern {
                    size.y *= 1.8;
                }
            }
            RunUpgrade::SmokeForm
            | RunUpgrade::LiveSmoke
            | RunUpgrade::DamagingDash
            | RunUpgrade::ChainHook
            | RunUpgrade::LooseSpring
            | RunUpgrade::EchoingSteel
            | RunUpgrade::HeavyLanding
            | RunUpgrade::Backblast
            | RunUpgrade::SplitBell
            | RunUpgrade::BloodPrice
            | RunUpgrade::Ambush
            | RunUpgrade::BellChoir
            | RunUpgrade::NeedleDance
            | RunUpgrade::LastRage
            | RunUpgrade::Thundercloud
            | RunUpgrade::EyeOfTheStorm => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_second_half_of_a_pair_says_what_it_completes() {
        let mut build = PlayerCombat::default();
        assert_eq!(build.completes(RunUpgrade::Ambush), None);
        build.grant(RunUpgrade::LooseSpring);
        let whole = Some(RunUpgrade::NeedleDance);
        assert_eq!(build.completes(RunUpgrade::Ambush), whole);
        assert_eq!(build.completes(RunUpgrade::LooseSpring), None);
        build.grant(RunUpgrade::Ambush);
        build.grant(RunUpgrade::LongBlades);
        build.grant(RunUpgrade::NeedleDance);
        // Both parts still work, the lists only show what they became.
        assert!(build.has(RunUpgrade::Ambush));
        let shown: Vec<_> = build.shown().collect();
        assert_eq!(shown, [RunUpgrade::LongBlades, RunUpgrade::NeedleDance]);
    }
}

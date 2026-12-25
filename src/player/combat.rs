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
}

impl RunUpgrade {
    /// Moves that come with a level, and which one.
    pub const LEARNED: [(i32, Self); 2] = [
        (3, Self::SmokeForm),
        (PlayerCombat::FINISHER_LEVEL, Self::FlipFinisher),
    ];

    /// It does nothing without this one.
    pub fn needs(self) -> Option<Self> {
        match self {
            Self::HeavyLanding => Some(Self::FlipFinisher),
            Self::LiveSmoke => Some(Self::SmokeForm),
            _ => None,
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
            | Self::LongBlades => Blade::Both,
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

    pub fn bell_choir(&self) -> bool {
        self.has(RunUpgrade::SplitBell) && self.has(RunUpgrade::Backblast)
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
            | RunUpgrade::Ambush => {}
        }
    }
}

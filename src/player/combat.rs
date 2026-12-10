use bevy::prelude::*;

#[derive(Clone, Copy)]
pub(crate) enum StrikePattern {
    Forward { size: Vec2, sweep: f32 },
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
        windup: 0.10,
        active: 0.14,
        recovery: 0.06,
        pattern: StrikePattern::Forward {
            size: Vec2::new(24.0, 28.0),
            sweep: 1.55,
        },
        lunge: 8.0,
        damage_scale: 1.0,
    };
}

const BASE_COMBO: [ComboStep; 3] = [
    ComboStep::OPENING,
    ComboStep {
        windup: 0.08,
        pattern: StrikePattern::Forward {
            size: Vec2::new(24.0, 28.0),
            sweep: -1.55,
        },
        ..ComboStep::OPENING
    },
    ComboStep {
        pattern: StrikePattern::Forward {
            size: Vec2::new(26.0, 32.0),
            sweep: 1.55,
        },
        lunge: 10.0,
        recovery: 0.08,
        ..ComboStep::OPENING
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum RunUpgrade {
    FlipFinisher,
    DamagingDash,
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

    pub fn has_finisher(&self) -> bool {
        self.upgrades.contains(&RunUpgrade::FlipFinisher)
    }

    pub fn has_damaging_dash(&self) -> bool {
        self.upgrades.contains(&RunUpgrade::DamagingDash)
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
                windup: 0.40,
                active: 0.16,
                recovery: 0.08,
                pattern: StrikePattern::Flip { radius: 25.0 },
                lunge: 0.0,
                damage_scale: 1.4,
            }),
            RunUpgrade::DamagingDash => {}
        }
    }
}

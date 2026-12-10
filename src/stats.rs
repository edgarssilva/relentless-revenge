use std::time::Duration;

use bevy::prelude::{
    Bundle, Commands, Component, Entity, MessageWriter, Query, Res, Time, Timer, With,
};

use crate::{enemy::Enemy, floor::EnemyKilledMessage, player::Player};

#[derive(Component)]
pub struct Health {
    pub current: u32,
    pub max: u32,
}

impl Health {
    pub fn new(max: u32) -> Self {
        Self { current: max, max }
    }

    pub fn damage(&mut self, damage: &Damage) {
        if let Some(health) = self.current.checked_sub(damage.amount) {
            self.current = health;
        } else {
            self.current = 0;
        }
    }
}

#[derive(Component, Clone, Copy)]
pub struct Damage {
    pub amount: u32,
}

impl Damage {
    pub fn new(amount: u32) -> Self {
        Self { amount }
    }
}

#[derive(Component)]
pub struct CriticalHit {
    pub chance: f64,
    pub multiplier: f32,
}

#[derive(Component)]
pub struct MovementSpeed {
    pub speed: u32,
}

impl MovementSpeed {
    pub fn new(speed: u32) -> Self {
        Self { speed }
    }
}

#[derive(Component)]
pub struct XP {
    pub amount: u32,
}

impl XP {
    pub fn new(xp: u32) -> Self {
        Self { amount: xp }
    }
}

#[derive(Component, Default)]
pub struct Money(pub u32);

#[derive(Component)]
pub struct Progression {
    pub base_xp: u32,
    pub multiplier: f32,
}

impl Progression {
    pub fn new(base_xp: u32, multiplier: f32) -> Self {
        Self {
            base_xp,
            multiplier,
        }
    }

    pub fn xp_to_level_up(&self, level: i32) -> u32 {
        (self.base_xp as f32 * self.multiplier.powi(level)) as u32
    }
}

#[derive(Component)]
pub struct Level {
    pub level: i32,
}

impl Level {
    pub(crate) fn default() -> Level {
        Self { level: 1 }
    }
}

#[derive(Component)]
pub struct Revenge {
    pub amount: f32,
    pub decay: f32,
    pub active_decay: f32,
    pub active: bool,
    pub total: f32,
}

impl Revenge {
    pub fn gain(&mut self, amount: f32) {
        self.amount = (self.amount + amount).min(self.total);
    }

    pub fn multiplier(&self) -> f32 {
        if self.active {
            1.5
        } else {
            1.0
        }
    }

    fn decay(&self) -> f32 {
        match self.active {
            true => self.active_decay,
            false => self.decay,
        }
    }
}

#[derive(Component)]
pub struct Cooldown {
    pub timer: Timer,
}
impl Cooldown {
    pub fn new(millis: u32) -> Self {
        Self {
            timer: Timer::from_seconds(millis as f32 / 1000., bevy::time::TimerMode::Once),
        }
    }

    pub fn is_ready(&self) -> bool {
        self.timer.is_finished()
    }

    pub fn reset(&mut self) {
        self.timer.reset();
    }

    pub fn update(&mut self, time: Duration) {
        self.timer.tick(time);
    }
}

//TODO: Check if a new method is needed
#[derive(Bundle)]
pub struct StatsBundle {
    pub health: Health,
    pub damage: Damage,
    pub speed: MovementSpeed,
    pub xp: XP,
    pub cooldown: Cooldown,
}

pub fn trigger_enemy_death(
    mut commands: Commands,
    query: Query<(Entity, &Health, Option<&Enemy>)>,
    mut enemy_kill_writer: MessageWriter<EnemyKilledMessage>,
) {
    for (entity, health, enemy) in query.iter() {
        if health.current == 0 {
            if enemy.is_some() {
                enemy_kill_writer.write(EnemyKilledMessage(entity));
            } else {
                commands.entity(entity).despawn();
            }
        }
    }
}

pub fn level_up(
    mut query: Query<
        (
            &XP,
            &Progression,
            &mut Health,
            &mut Damage,
            &mut MovementSpeed,
            &mut Level,
        ),
        With<Player>,
    >,
) {
    for (xp, progression, mut health, mut damage, mut speed, mut level) in query.iter_mut() {
        if xp.amount >= progression.xp_to_level_up(level.level as i32) {
            //TODO: Add proper stats progression
            health.max += (health.max as f32 * progression.multiplier / 100.) as u32;
            health.current = health.max;

            speed.speed += (speed.speed as f32 * progression.multiplier / 100.) as u32;

            damage.amount += (damage.amount as f32 * progression.multiplier / 50.) as u32;

            level.level += 1;
        }
    }
}

pub fn revenge_mode(mut query: Query<&mut Revenge>, time: Res<Time>) {
    for mut revenge in &mut query {
        if revenge.amount >= revenge.total {
            revenge.active = true;
        }

        revenge.amount = (revenge.amount - revenge.decay() * time.delta_secs()).max(0.0);
        if revenge.amount == 0.0 {
            revenge.active = false;
        }
    }
}

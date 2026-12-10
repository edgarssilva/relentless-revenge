use std::time::Duration;

use bevy::prelude::{
    Bundle, Commands, Component, Entity, MessageWriter, Query, Res, Time, Timer, With, Without,
};

use crate::{
    boss::Boss,
    enemy::Enemy,
    floor::EnemyKilledMessage,
    player::{
        combat::{PlayerCombat, RunUpgrade},
        Player, PlayerLevelUp,
    },
};

#[derive(Component)]
pub struct Health {
    pub current: u32,
    pub max: u32,
}

impl Health {
    pub fn new(max: u32) -> Self {
        Self { current: max, max }
    }

    pub fn damage(&mut self, damage: &Damage) -> u32 {
        let lost = self.current.min(damage.amount);
        self.current -= lost;
        lost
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

impl Default for Revenge {
    fn default() -> Self {
        Self {
            amount: 0.0,
            decay: 2.5,
            active_decay: 14.0,
            active: false,
            total: 125.0,
        }
    }
}

impl Revenge {
    pub fn record_damage(&mut self, damage_dealt: u32) {
        if !self.active {
            self.amount = (self.amount + damage_dealt as f32 * 0.075).min(self.total);
        }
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
    query: Query<(Entity, &Health, Option<&Enemy>), Without<Boss>>,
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
            &mut PlayerCombat,
        ),
        With<Player>,
    >,
    mut notices: MessageWriter<PlayerLevelUp>,
) {
    for (xp, progression, mut health, mut damage, mut speed, mut level, mut combat) in
        query.iter_mut()
    {
        if health.current > 0 && xp.amount >= progression.xp_to_level_up(level.level) {
            //TODO: Add proper stats progression
            health.max += (health.max as f32 * progression.multiplier / 100.) as u32;
            health.current = health.max;

            speed.speed += 2;

            damage.amount += (damage.amount as f32 * progression.multiplier / 50.) as u32;

            level.level += 1;
            let unlocked_finisher =
                level.level >= PlayerCombat::FINISHER_LEVEL && !combat.has_finisher();
            if unlocked_finisher {
                combat.grant(RunUpgrade::FlipFinisher);
            }
            notices.write(PlayerLevelUp {
                level: level.level,
                unlocked_finisher,
            });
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

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::*;

    #[test]
    fn revenge_takes_sustained_damage_and_cannot_refill_while_active() {
        let mut revenge = Revenge::default();
        revenge.record_damage(600);
        assert!(revenge.amount < revenge.total * 0.5);

        revenge.record_damage(2000);
        assert_eq!(revenge.amount, revenge.total);
        revenge.active = true;
        revenge.amount = 40.0;
        revenge.record_damage(600);
        assert_eq!(revenge.amount, 40.0);
    }

    #[test]
    fn flip_unlocks_at_level_six() {
        let mut app = App::new();
        app.add_message::<PlayerLevelUp>()
            .add_systems(Update, level_up);
        let progression = Progression::new(100, 1.5);
        let xp_for_five = progression.xp_to_level_up(4);
        let xp_for_six = progression.xp_to_level_up(5);
        let player = app
            .world_mut()
            .spawn((
                Player,
                XP::new(xp_for_five),
                progression,
                Health::new(100),
                Damage::new(10),
                MovementSpeed::new(36),
                Level { level: 4 },
                PlayerCombat::default(),
            ))
            .id();

        app.update();
        assert_eq!(app.world().get::<Level>(player).unwrap().level, 5);
        assert!(!app
            .world()
            .get::<PlayerCombat>(player)
            .unwrap()
            .has_finisher());
        app.world_mut().get_mut::<XP>(player).unwrap().amount = xp_for_six;
        app.update();

        assert_eq!(app.world().get::<Level>(player).unwrap().level, 6);
        assert!(app
            .world()
            .get::<PlayerCombat>(player)
            .unwrap()
            .has_finisher());
        assert_eq!(
            app.world()
                .get::<PlayerCombat>(player)
                .unwrap()
                .steps()
                .len(),
            4
        );
        assert_eq!(app.world().get::<MovementSpeed>(player).unwrap().speed, 40);
    }
}

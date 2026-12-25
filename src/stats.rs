use std::time::Duration;

use bevy::prelude::{
    Bundle, Commands, Component, Entity, MessageWriter, Query, Res, ResMut, Time, Timer, Vec2, With,
    Without,
};

use crate::{
    boss::Boss,
    enemy::Enemy,
    floor::EnemyKilledMessage,
    manifest::player::Growth,
    player::{
        combat::{PlayerCombat, RunUpgrade},
        Player, PlayerLevelUp,
    },
    progression::{LevelHealing, Save},
};

#[derive(Component)]
pub struct Health {
    pub current: u32,
    pub max: u32,
    /// Nothing can hurt him right now.
    pub safe: bool,
}

impl Health {
    pub fn new(max: u32) -> Self {
        Self { current: max, max, safe: false }
    }

    pub fn heal(&mut self, amount: u32) {
        self.current = self.current.saturating_add(amount).min(self.max);
    }

    pub fn damage(&mut self, damage: &Damage) -> u32 {
        if self.safe {
            return 0;
        }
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
pub struct Progression(pub Growth);

impl Progression {
    /// Total XP needed to leave a level. Each step asks for a fixed bit more than the last.
    pub fn xp_to_level_up(&self, level: i32) -> u32 {
        self.0.xp_curve * (level * level) as u32
    }

    /// Damage gained on leaving a level. Carries the fraction over to the next one.
    fn damage_gain(&self, level: i32) -> u32 {
        let total = |levels: i32| (self.0.level_damage * levels as f32).round() as u32;
        total(level) - total(level - 1)
    }
}

#[derive(Component)]
pub struct Level {
    pub level: i32,
}

impl Default for Level {
    fn default() -> Self {
        Self { level: 1 }
    }
}

/// Which of his two blades a hit belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Blade {
    Red,
    Blue,
    Both,
}

#[derive(Component)]
pub struct Revenge {
    pub amount: f32,
    /// How much of the amount came from the red blade. The rest is blue.
    pub red: f32,
    /// Where the two sides met, zero to one, while Revenge is on.
    pub meet: f32,
    pub decay: f32,
    pub active_decay: f32,
    pub active: bool,
    /// Seconds this Revenge has been going.
    pub lasted: f32,
    pub total: f32,
}

impl Default for Revenge {
    fn default() -> Self {
        Self {
            amount: 0.0,
            red: 0.0,
            meet: 0.5,
            decay: 2.5,
            active_decay: 14.0,
            active: false,
            lasted: 0.0,
            total: 125.0,
        }
    }
}

impl Revenge {
    /// Hits hold the bar up in Revenge. After this many seconds it drains faster and
    /// faster, twice as fast after another `TIRING`, so even a crowd can't feed it forever.
    const FRESH: f32 = 12.0;
    const TIRING: f32 = 8.0;

    /// One full basic hit always fills the same amount, however strong he has become.
    /// Revenge makes his hits stronger, but they don't fill more for it.
    pub fn record(&mut self, damage_dealt: u32, basic_hit: &Damage, blade: Blade) {
        let basic = basic_hit.amount.max(1) as f32 * self.multiplier();
        self.fill(damage_dealt as f32 / basic * 2.25, blade);
    }

    pub fn fill(&mut self, rage: f32, blade: Blade) {
        let gain = rage.min(self.total - self.amount);
        self.amount += gain;
        self.red += gain
            * match blade {
                // Both blades are one now, so any hit fills the bar from where they met.
                _ if self.active => self.meet,
                Blade::Red => 1.0,
                Blade::Blue => 0.0,
                Blade::Both => 0.5,
            };
    }

    /// The red and the blue part of the bar, zero to one.
    pub fn sides(&self) -> Vec2 {
        Vec2::new(self.red, self.amount - self.red) / self.total.max(1.0)
    }

    /// What is left of the bar in Revenge. It runs out from both ends to where they met.
    pub fn span(&self, left: f32) -> (f32, f32) {
        (
            self.meet * (1.0 - left),
            self.meet + (1.0 - self.meet) * left,
        )
    }

    /// One when red and blue met in the middle, zero when only one blade was used.
    pub fn balance(&self) -> f32 {
        1.0 - (self.meet * 2.0 - 1.0).abs()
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
            // Up to 35% longer when both blades did the same work.
            true => {
                let tired = 1.0 + (self.lasted - Self::FRESH).max(0.0) / Self::TIRING;
                self.active_decay * tired / (1.0 + 0.35 * self.balance())
            }
            false => self.decay,
        }
    }
}

#[derive(Component)]
pub struct Cooldown {
    reserve: bool,
    pub timer: Timer,
}
impl Cooldown {
    pub fn new(millis: u32) -> Self {
        Self {
            reserve: false,
            timer: Timer::from_seconds(millis as f32 / 1000., bevy::time::TimerMode::Once),
        }
    }

    pub fn is_ready(&self) -> bool {
        self.reserve || self.timer.is_finished()
    }

    pub fn charges(&self) -> u8 {
        self.reserve as u8 + self.timer.is_finished() as u8
    }

    pub fn spend_dash(&mut self, double: bool) {
        if self.timer.is_finished() {
            self.timer.reset();
            self.reserve = double;
        } else {
            // Spending the final charge leaves the first recharge running.
            self.reserve = false;
        }
    }

    pub fn recharge_dash(&mut self, time: Duration, double: bool) {
        let overflow = time.saturating_sub(self.timer.remaining());
        self.update(time);
        if double && !self.reserve && self.timer.is_finished() {
            self.reserve = true;
            self.timer.reset();
            self.timer.tick(overflow);
        }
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
    mut save: Option<ResMut<Save>>,
) {
    for (xp, progression, mut health, mut damage, mut speed, mut level, mut combat) in
        query.iter_mut()
    {
        if health.current > 0 && xp.amount >= progression.xp_to_level_up(level.level) {
            health.max += progression.0.level_health;
            let healing = save
                .as_mut()
                .map_or(LevelHealing::Locked, |save| save.gain_level());
            // The health he gains comes full. The rest only closes once he has earned it.
            let healed = match healing {
                LevelHealing::Locked => progression.0.level_health,
                _ => (health.max as f32 * progression.0.level_heal).round() as u32,
            };
            health.heal(healed);
            speed.speed += progression.0.level_speed;
            damage.amount += progression.damage_gain(level.level);

            level.level += 1;
            let learned = RunUpgrade::LEARNED
                .into_iter()
                .find(|&(at, power)| level.level >= at && !combat.has(power))
                .map(|(_, power)| power);
            if let Some(power) = learned {
                combat.grant(power);
            }
            notices.write(PlayerLevelUp {
                level: level.level,
                learned,
                healing,
            });
        }
    }
}

pub fn revenge_mode(mut query: Query<&mut Revenge>, time: Res<Time>) {
    for mut revenge in &mut query {
        if revenge.amount >= revenge.total && !revenge.active {
            revenge.active = true;
            revenge.lasted = 0.0;
            revenge.meet = (revenge.red / revenge.amount).clamp(0.0, 1.0);
        }

        if revenge.active {
            revenge.lasted += time.delta_secs();
        }
        let before = revenge.amount;
        revenge.amount = (before - revenge.decay() * time.delta_secs()).max(0.0);
        if revenge.amount == 0.0 {
            revenge.active = false;
            revenge.red = 0.0;
        } else {
            revenge.red *= revenge.amount / before;
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::*;

    #[test]
    fn second_dash_preserves_partial_recharge() {
        let mut dash = Cooldown::new(650);
        dash.recharge_dash(Duration::from_millis(1300), true);
        assert_eq!(dash.charges(), 2);
        dash.spend_dash(true);
        dash.recharge_dash(Duration::from_millis(550), true);
        assert_eq!(dash.charges(), 1);
        dash.spend_dash(true);
        assert!(!dash.is_ready());
        dash.recharge_dash(Duration::from_millis(110), true);
        assert_eq!(dash.charges(), 1);
        dash.recharge_dash(Duration::from_millis(640), true);
        assert_eq!(dash.charges(), 2);
    }

    #[test]
    fn revenge_takes_sustained_damage_and_hits_hold_it_up() {
        let mut revenge = Revenge::default();
        revenge.record(600, &Damage::new(30), Blade::Both);
        assert!(revenge.amount < revenge.total * 0.5);

        revenge.record(2000, &Damage::new(30), Blade::Both);
        assert_eq!(revenge.amount, revenge.total);
        revenge.active = true;
        revenge.amount = 40.0;
        // A full hit is 45 in Revenge, and still fills the same.
        revenge.record(45, &Damage::new(30), Blade::Red);
        assert_eq!(revenge.amount, 42.25);
        revenge.record(9000, &Damage::new(30), Blade::Red);
        assert_eq!(revenge.amount, revenge.total);
    }

    #[test]
    fn fighting_makes_revenge_longer_but_never_endless() {
        // Even sides, then this many full hits every 0.4 seconds.
        let seconds = |targets: u32| {
            let mut app = App::new();
            app.init_resource::<Time>()
                .add_systems(Update, revenge_mode);
            let mut rage = Revenge::default();
            rage.fill(125.0, Blade::Both);
            let id = app.world_mut().spawn(rage).id();
            for frame in 1..12_000 {
                app.world_mut()
                    .resource_mut::<Time>()
                    .advance_by(Duration::from_millis(10));
                app.update();
                let mut rage = app.world_mut().get_mut::<Revenge>(id).unwrap();
                if !rage.active {
                    return frame as f32 / 100.0;
                }
                if frame % 40 == 0 {
                    rage.record(45 * targets, &Damage::new(30), Blade::Both);
                }
            }
            panic!("it never ended");
        };
        let [idle, duel, crowd, horde] = [0, 1, 5, 20].map(seconds);
        println!("{idle} {duel} {crowd} {horde}");
        assert!((idle - 12.05).abs() < 0.1, "{idle}");
        assert!(duel > idle + 4.0, "{duel}");
        assert!(crowd > duel + 4.0, "{crowd}");
        assert!(horde < 120.0, "{horde}");
    }

    #[test]
    fn both_sides_fill_one_bar_and_the_middle_lasts_longer() {
        let seconds = |hits: &[(f32, Blade)]| {
            let mut app = App::new();
            app.init_resource::<Time>()
                .add_systems(Update, revenge_mode);
            let mut rage = Revenge::default();
            for &(amount, blade) in hits {
                rage.fill(amount, blade);
            }
            let id = app.world_mut().spawn(rage).id();
            let mut frames = 0;
            loop {
                app.world_mut()
                    .resource_mut::<Time>()
                    .advance_by(Duration::from_millis(10));
                app.update();
                if !app.world().get::<Revenge>(id).unwrap().active {
                    break;
                }
                frames += 1;
            }
            assert!(frames == 0 || app.world().get::<Revenge>(id).unwrap().red == 0.0);
            frames as f32 / 100.0
        };
        let only_red = seconds(&[(125.0, Blade::Red)]);
        let mixed = seconds(&[(60.0, Blade::Red), (60.0, Blade::Blue), (5.0, Blade::Both)]);
        assert!((only_red - 125.0 / 14.0).abs() < 0.05, "{only_red}");
        assert!((mixed - 125.0 * 1.35 / 14.0).abs() < 0.05, "{mixed}");
        assert_eq!(seconds(&[(100.0, Blade::Red)]), 0.0);
    }

    #[test]
    fn flip_unlocks_at_level_six() {
        let mut app = App::new();
        app.add_message::<PlayerLevelUp>()
            .add_systems(Update, level_up);
        let progression = Progression(Growth {
            xp_curve: 100,
            level_health: 15,
            level_damage: 1.8,
            level_speed: 2,
            level_heal: 0.35,
        });
        let xp_for_five = progression.xp_to_level_up(4);
        let xp_for_six = progression.xp_to_level_up(5);
        let player = app
            .world_mut()
            .spawn((
                Player,
                XP::new(xp_for_five),
                progression,
                Health { current: 50, ..Health::new(100) },
                Damage::new(10),
                MovementSpeed::new(36),
                Level { level: 4 },
                PlayerCombat::default(),
            ))
            .id();

        app.update();
        assert_eq!(app.world().get::<Level>(player).unwrap().level, 5);
        // Healing is not earned yet, so only the health he gained comes full.
        let health = app.world().get::<Health>(player).unwrap();
        assert_eq!((health.current, health.max), (65, 115));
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

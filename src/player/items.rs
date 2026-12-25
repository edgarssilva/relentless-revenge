//! Things he finds and keeps until the run ends. They bend the run instead of the numbers:
//! see `drops` for how they lie on the floor. Names and looks are still placeholders.
use bevy::prelude::*;

use super::{smoke_form::SmokeForm, Player, PlayerHit};
use crate::{
    drops::Told,
    floor::SpawnFloorEntitiesMessage,
    game_states::ingame::InGameSet,
    stats::{Damage, Health, Money, Revenge},
    GameState,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Item {
    SecondShadow,
    CrackedCrown,
    BlackCandle,
    LongNight,
    StormJar,
    GreedyCoin,
}

impl Item {
    pub const ALL: [Self; 6] = [
        Self::SecondShadow,
        Self::CrackedCrown,
        Self::BlackCandle,
        Self::LongNight,
        Self::StormJar,
        Self::GreedyCoin,
    ];

    /// How often it drops next to the others.
    pub fn weight(self) -> u32 {
        match self {
            Self::SecondShadow | Self::CrackedCrown => 1,
            Self::BlackCandle | Self::LongNight | Self::StormJar => 3,
            Self::GreedyCoin => 6,
        }
    }

    /// It also takes something, so he never picks it up by accident.
    pub fn has_a_price(self) -> bool {
        matches!(self, Self::CrackedCrown | Self::BlackCandle | Self::LongNight)
    }

    /// Its name, and what it does in one short line.
    pub fn words(self) -> (&'static str, &'static str) {
        match self {
            Self::SecondShadow => ("Second Shadow", "Get up once after you die"),
            Self::CrackedCrown => ("Cracked Crown", "An elite waits on every floor"),
            Self::BlackCandle => ("Black Candle", "Double damage, half your health"),
            Self::LongNight => ("Long Night", "Revenge lasts twice as long, Rage fills slower"),
            Self::StormJar => ("Storm Jar", "Every floor starts with half your Rage"),
            Self::GreedyCoin => ("Greedy Coin", "Double gold, but every hit costs some"),
        }
    }
}

#[derive(Component, Default)]
pub(crate) struct Items {
    held: Vec<Item>,
    /// Gold he only has because of the Greedy Coin. More than this is never lost.
    extra_gold: u32,
}

impl Items {
    pub fn has(&self, item: Item) -> bool {
        self.held.contains(&item)
    }

    pub fn held(&self) -> &[Item] {
        &self.held
    }

    pub fn take(
        &mut self,
        item: Item,
        health: &mut Health,
        damage: &mut Damage,
        rage: &mut Revenge,
    ) {
        if self.has(item) {
            return;
        }
        self.held.push(item);
        match item {
            Item::BlackCandle => {
                damage.amount = self.damage(damage.amount);
                health.max = self.health(health.max).max(1);
                health.current = health.current.min(health.max);
            }
            Item::LongNight => rage.long = true,
            Item::StormJar => rage.raise(HALF),
            Item::SecondShadow | Item::CrackedCrown | Item::GreedyCoin => {}
        }
    }

    /// Damage he gains is worth this much to him.
    pub fn damage(&self, gain: u32) -> u32 {
        gain * if self.has(Item::BlackCandle) { 2 } else { 1 }
    }

    pub fn health(&self, gain: u32) -> u32 {
        gain / if self.has(Item::BlackCandle) { 2 } else { 1 }
    }

    /// What a coin is worth to him.
    pub fn gold(&mut self, amount: u32) -> u32 {
        if !self.has(Item::GreedyCoin) {
            return amount;
        }
        self.extra_gold = self.extra_gold.saturating_add(amount);
        amount.saturating_mul(2)
    }
}

const HALF: f32 = 0.5;
/// How long he lies in smoke before anything can hurt him again, see `SmokeForm::rise`.
const BACK_WITH: f32 = 0.5;

pub(crate) fn register(app: &mut App) {
    app.add_systems(
        Update,
        (
            open_floor
                .after(crate::rendering::cinematic::on_spawn)
                .before(InGameSet::Normal),
            // One hit can not both kill him and take the gold he gets up with.
            (lose_gold, get_up)
                .chain()
                .in_set(InGameSet::Post)
                .after(crate::player::dash::update_dash_strike)
                .before(crate::floor::resolve_boss_defeat)
                .before(crate::stats::trigger_enemy_death),
        )
            .run_if(in_state(GameState::InGame)),
    );
}

fn open_floor(
    mut floors: MessageReader<SpawnFloorEntitiesMessage>,
    mut players: Query<(&Items, &mut Revenge), With<Player>>,
) {
    if floors.read().last().is_none() {
        return;
    }
    for (items, mut rage) in &mut players {
        if items.has(Item::StormJar) {
            rage.raise(HALF);
        }
    }
}

/// Every hit costs as much gold as it hurt, but only what the coin itself gave him.
fn lose_gold(
    mut hits: MessageReader<PlayerHit>,
    mut players: Query<(&mut Items, &mut Money), With<Player>>,
) {
    let hurt: u32 = hits.read().map(|hit| hit.0).sum();
    if hurt == 0 {
        return;
    }
    for (mut items, mut money) in &mut players {
        let lost = hurt.min(items.extra_gold).min(money.0);
        if lost > 0 {
            items.extra_gold -= lost;
            money.0 -= lost;
        }
    }
}

fn get_up(
    mut players: Query<(&mut Items, &mut Health, &mut SmokeForm), With<Player>>,
    mut told: MessageWriter<Told>,
) {
    for (mut items, mut health, mut smoke) in &mut players {
        if health.current > 0 || !items.has(Item::SecondShadow) {
            continue;
        }
        items.held.retain(|&item| item != Item::SecondShadow);
        health.current = ((health.max as f32 * BACK_WITH) as u32).max(1);
        smoke.rise();
        told.write(Told {
            title: Item::SecondShadow.words().0.into(),
            line: "You got up. It is gone now".into(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn him(items: &[Item]) -> (Items, Health, Damage, Revenge) {
        let (mut held, mut health, mut damage, mut rage) = (
            Items::default(),
            Health::new(250),
            Damage::new(30),
            Revenge::default(),
        );
        for &item in items {
            held.take(item, &mut health, &mut damage, &mut rage);
        }
        (held, health, damage, rage)
    }

    #[test]
    fn the_candle_trades_health_for_damage_once() {
        let (items, health, damage, _) = him(&[Item::BlackCandle, Item::BlackCandle]);
        assert_eq!((health.current, health.max, damage.amount), (125, 125, 60));
        // What he gains later is traded the same way.
        assert_eq!((items.damage(2), items.health(15)), (4, 7));
    }

    #[test]
    fn a_jar_never_takes_rage_away() {
        let (.., mut rage) = him(&[Item::StormJar]);
        assert_eq!(rage.amount, rage.total * 0.5);
        assert_eq!(rage.sides(), Vec2::splat(0.25));
        rage.fill(40., crate::stats::Blade::Red);
        let before = rage.amount;
        rage.raise(HALF);
        assert_eq!(rage.amount, before);
    }

    #[test]
    fn he_gets_up_once_and_the_coin_never_costs_his_own_gold() {
        let mut app = App::new();
        app.add_message::<PlayerHit>()
            .add_message::<Told>()
            .add_systems(Update, (lose_gold, get_up).chain());
        let (mut items, mut health, _, _) = him(&[Item::SecondShadow, Item::GreedyCoin]);
        health.current = 0;
        let mut money = Money(500);
        money.0 += items.gold(10);
        let player = app
            .world_mut()
            .spawn((Player, items, health, money, SmokeForm::default()))
            .id();
        app.world_mut().write_message(PlayerHit(40));
        app.update();
        let him = app.world().entity(player);
        assert_eq!(him.get::<Health>().unwrap().current, 125);
        assert!(him.get::<SmokeForm>().unwrap().on());
        assert_eq!(him.get::<Money>().unwrap().0, 510);
        assert_eq!(him.get::<Items>().unwrap().held(), [Item::GreedyCoin]);

        app.world_mut().get_mut::<Health>(player).unwrap().current = 0;
        app.update();
        assert_eq!(app.world().get::<Health>(player).unwrap().current, 0);
    }
}

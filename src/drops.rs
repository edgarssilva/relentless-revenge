//! What an elite leaves on the floor: something for this run, or two of his powers grown
//! into one. He takes it by walking into it, only one with a price asks for a key first.
use bevy::prelude::*;
use leafwing_input_manager::prelude::ActionState;
use turborand::{rng::Rng, TurboRand};

use crate::{
    enemy::{Elite, Enemy},
    floor::{CombatPlaytest, EnemyKilledMessage, FloorResource},
    game_states::ingame::InGameSet,
    map::generation::MapResource,
    player::{
        combat::{PlayerCombat, RunUpgrade},
        items::{Item, Items},
        Player, PlayerActions,
    },
    stats::{Damage, Health, Revenge},
    GameState,
};

/// Close enough to take it.
pub(crate) const REACH: f32 = 9.;
/// It jumps out of the elite first.
const READY: f32 = 0.6;
/// Any creature can carry something, one in this many. A run has about 600 of them.
const LUCK: u32 = 600;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Loot {
    Item(Item),
    /// Two powers that grew into one.
    Power(RunUpgrade),
}

impl Loot {
    pub fn words(self) -> (&'static str, &'static str) {
        match self {
            Self::Item(item) => item.words(),
            Self::Power(power) => power.words(),
        }
    }

    pub fn has_a_price(self) -> bool {
        matches!(self, Self::Item(item) if item.has_a_price())
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Drop {
    pub loot: Loot,
    pub at: Vec2,
    pub age: f32,
}

/// Something happened that deserves a line in the middle of the screen.
#[derive(Message)]
pub(crate) struct Told {
    pub title: String,
    pub line: String,
}

pub(crate) fn register(app: &mut App) {
    app.add_message::<Told>().add_systems(
        Update,
        (
            fall.after(InGameSet::Normal)
                .before(crate::floor::enemy_killed)
                .before(InGameSet::Post),
            take.run_if(crate::rendering::cinematic::playing)
                .after(crate::rendering::cinematic::on_spawn)
                .before(InGameSet::Normal),
        )
            .run_if(in_state(GameState::InGame))
            .run_if(CombatPlaytest::disabled),
    );
}

/// Two powers that are ready to become one come before any item.
fn roll(rng: &Rng, build: &PlayerCombat, items: &Items, lying: &[Drop]) -> Option<Loot> {
    let new = |loot: Loot| !lying.iter().any(|drop| drop.loot == loot);
    let ready: Vec<_> = RunUpgrade::EVOLUTIONS
        .into_iter()
        .filter(|&power| !build.has(power) && power.needs().iter().all(|&part| build.has(part)))
        .map(Loot::Power)
        .filter(|&loot| new(loot))
        .collect();
    rng.sample(&ready)
        .copied()
        .or_else(|| find(rng, items, lying).map(Loot::Item))
}

fn find(rng: &Rng, items: &Items, lying: &[Drop]) -> Option<Item> {
    let left: Vec<_> = Item::ALL
        .into_iter()
        .filter(|&item| !items.has(item) && !lying.iter().any(|d| d.loot == Loot::Item(item)))
        .collect();
    rng.weighted_sample(&left, |(&item, _)| f64::from(item.weight()) / 6.)
        .copied()
}

fn fall(
    mut kills: MessageReader<EnemyKilledMessage>,
    enemies: Query<(&Transform, Has<Elite>), With<Enemy>>,
    players: Query<(&Transform, &PlayerCombat, &Items), With<Player>>,
    map: Res<MapResource>,
    mut floor: ResMut<FloorResource>,
    rng: Local<Rng>,
) {
    let Ok((hero, build, items)) = players.single() else {
        return;
    };
    for kill in kills.read() {
        let Ok((body, elite)) = enemies.get(kill.0) else {
            continue;
        };
        let loot = if elite {
            roll(&rng, build, items, &floor.drops)
        } else if rng.u32(0..LUCK) == 0 {
            find(&rng, items, &floor.drops).map(Loot::Item)
        } else {
            None
        };
        let Some(loot) = loot else { continue };
        // Some of them fly. Then it lands with him instead of in a hole.
        let at = body.translation.xy();
        let stands = map.get_tile_at_world_pos(&at).is_some_and(|tile| tile.walkable)
            && map.clip_player_move(at, at) == at;
        let at = if stands { at } else { hero.translation.xy() };
        floor.drops.push(Drop { loot, at, age: 0. });
    }
}

fn take(
    time: Res<Time>,
    mut players: Query<
        (
            &Transform,
            &ActionState<PlayerActions>,
            &mut PlayerCombat,
            &mut Items,
            &mut Health,
            &mut Damage,
            &mut Revenge,
        ),
        With<Player>,
    >,
    mut floor: ResMut<FloorResource>,
    mut told: MessageWriter<Told>,
) {
    if floor.drops.is_empty() {
        return;
    }
    let Ok((body, input, mut build, mut items, mut health, mut damage, mut rage)) =
        players.single_mut()
    else {
        return;
    };
    if health.current == 0 {
        return;
    }
    let hero = body.translation.xy();
    for drop in &mut floor.drops {
        drop.age += time.delta_secs();
    }
    let taken = floor.drops.iter().position(|drop| {
        drop.age > READY
            && hero.distance(drop.at) < REACH
            && (!drop.loot.has_a_price() || input.just_pressed(&PlayerActions::Take))
    });
    let Some(taken) = taken else { return };
    let loot = floor.drops.remove(taken).loot;
    match loot {
        Loot::Item(item) => items.take(item, &mut health, &mut damage, &mut rage),
        Loot::Power(power) => build.grant(power),
    }
    let (title, line) = loot.words();
    told.write(Told {
        title: title.into(),
        line: line.into(),
    });
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use turborand::SeededCore;

    use super::*;

    #[test]
    fn a_ready_pair_comes_first_and_nothing_comes_twice() {
        let rng = Rng::with_seed(4);
        let mut build = PlayerCombat::default();
        let mut items = Items::default();
        let mut lying = Vec::new();
        build.grant(RunUpgrade::Backblast);
        assert!(matches!(roll(&rng, &build, &items, &lying), Some(Loot::Item(_))));
        build.grant(RunUpgrade::SplitBell);
        let choir = Loot::Power(RunUpgrade::BellChoir);
        assert_eq!(roll(&rng, &build, &items, &lying), Some(choir));
        // It already lies there, so the next elite has something else.
        lying.push(Drop { loot: choir, at: Vec2::ZERO, age: 0. });
        assert!(matches!(roll(&rng, &build, &items, &lying), Some(Loot::Item(_))));
        lying.clear();
        build.grant(RunUpgrade::BellChoir);
        for _ in Item::ALL {
            let Some(Loot::Item(item)) = roll(&rng, &build, &items, &lying) else {
                panic!("There is an item left");
            };
            assert!(!items.has(item));
            let (mut health, mut damage) = (Health::new(100), Damage::new(10));
            items.take(item, &mut health, &mut damage, &mut Revenge::default());
        }
        assert_eq!(roll(&rng, &build, &items, &lying), None);
    }

    #[test]
    fn very_rare_ones_are_very_rare() {
        let rng = Rng::with_seed(9);
        let found = |wanted: Item| {
            (0..17_000)
                .filter(|_| find(&rng, &Items::default(), &[]) == Some(wanted))
                .count() as f32
                / 1000.
        };
        assert!((found(Item::SecondShadow) - 1.).abs() < 0.2);
        assert!((found(Item::GreedyCoin) - 6.).abs() < 0.4);
    }

    #[test]
    fn he_walks_into_a_gift_but_a_price_waits_for_the_key() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_message::<Told>()
            .insert_resource(FloorResource {
                drops: [Item::StormJar, Item::BlackCandle]
                    .map(|item| Drop { loot: Loot::Item(item), at: Vec2::ZERO, age: 0. })
                    .into(),
                ..default()
            })
            .add_systems(Update, take);
        let him = app
            .world_mut()
            .spawn((
                Player,
                Transform::default(),
                ActionState::<PlayerActions>::default(),
                PlayerCombat::default(),
                Items::default(),
                Health::new(100),
                Damage::new(10),
                Revenge::default(),
            ))
            .id();
        app.update();
        let held = |app: &App| app.world().get::<Items>(him).unwrap().held().to_vec();
        assert!(held(&app).is_empty());
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs(1));
        app.update();
        app.update();
        assert_eq!(held(&app), [Item::StormJar]);
        app.world_mut()
            .get_mut::<ActionState<PlayerActions>>(him)
            .unwrap()
            .press(&PlayerActions::Take);
        app.update();
        assert_eq!(held(&app), [Item::StormJar, Item::BlackCandle]);
        assert!(app.world().resource::<FloorResource>().drops.is_empty());
    }
}

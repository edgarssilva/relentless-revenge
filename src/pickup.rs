use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::{
    enemy::Enemy,
    floor::EnemyKilledMessage,
    layers::world_z,
    player::{items::Items, Player},
    rendering::{Orb, OrbLooks},
    stats::{Health, Money, XP},
};

/// From here they fly to him. The screen is 192 wide.
const MAGNET_RADIUS: f32 = 44.0;
const COLLECT_RADIUS: f32 = 1.35;
/// Faster than he can run or dash away, also late in a run.
const FASTEST: f32 = 150.0;
const PULL: f32 = 170.0;
const BURST_TIME: f32 = 0.28;
const ORB_HEIGHT: f32 = 2.8;
const GOLDEN_TURN: f32 = 0.618_034;

#[derive(Clone, Copy)]
enum Reward {
    Experience(u32),
    Money(u32),
}

#[derive(Component)]
pub(crate) struct Pickup {
    reward: Reward,
    origin: Vec3,
    scatter: Vec2,
    age: f32,
    pull_speed: f32,
}

/// How a creature's experience splits: a few orbs, more from a strong one.
fn pieces(amount: u32) -> impl Iterator<Item = u32> {
    let count = match amount {
        0 => 0,
        1..=2 => 1,
        3..100 => 3,
        _ => 5,
    };
    (0..count).map(move |n| amount / count + u32::from(n < amount % count))
}

pub(crate) fn spawn_pickups(
    mut commands: Commands,
    mut kills: MessageReader<EnemyKilledMessage>,
    enemies: Query<(&Transform, &XP, Option<&Money>), With<Enemy>>,
    looks: Res<OrbLooks>,
) {
    for kill in kills.read() {
        let Ok((enemy, xp, money)) = enemies.get(kill.0) else {
            continue;
        };
        let origin = enemy.translation.xy().extend(world_z::MAP + ORB_HEIGHT);
        let gold = money.map_or(0, |money| money.0);
        let rewards: Vec<_> = pieces(xp.amount)
            .map(Reward::Experience)
            .chain((gold > 0).then_some(Reward::Money(gold)))
            .collect();

        // They burst out in a circle, each time turned another way.
        let start = kill.0.index_u32() as f32 * GOLDEN_TURN;
        for (n, &reward) in rewards.iter().enumerate() {
            let turn = (start + n as f32 / rewards.len() as f32).fract();
            let coin = matches!(reward, Reward::Money(_));
            let far = if n % 2 == 0 { 7.0 } else { 5.2 };
            commands.spawn((
                Pickup {
                    reward,
                    origin,
                    scatter: Vec2::from_angle(turn * TAU) * far,
                    // One after the other, so they reach him as a string.
                    age: -0.04 * n as f32,
                    pull_speed: 0.0,
                },
                looks.dress(coin, if coin { 1.1 } else { 0.95 }, turn),
                Transform::from_translation(origin),
            ));
        }
    }
}

pub(crate) fn collect_pickups(
    mut commands: Commands,
    time: Res<Time>,
    mut players: Query<
        (&Transform, &Health, &mut XP, &mut Money, Option<&mut Items>),
        (With<Player>, Without<Pickup>),
    >,
    mut pickups: Query<(Entity, &mut Transform, &mut Pickup, &mut Orb), Without<Player>>,
) {
    let Ok((player, health, mut xp, mut money, mut items)) = players.single_mut() else {
        return;
    };
    if health.current == 0 {
        return;
    }

    let target = player.translation;
    let dt = time.delta_secs();
    for (entity, mut transform, mut pickup, mut orb) in &mut pickups {
        if pickup.pull_speed == 0.0 {
            pickup.age += dt;
            let burst = (pickup.age / BURST_TIME).clamp(0.0, 1.0);
            let bob = if burst < 1.0 {
                2.2 * (burst * std::f32::consts::PI).sin()
            } else {
                0.35 * ((pickup.age - BURST_TIME) * 5.0).sin()
            };
            transform.translation =
                pickup.origin + (pickup.scatter * (1.0 - (1.0 - burst).powi(2))).extend(bob);

            // Measured from where the creature fell, so all of its orbs come together.
            if burst < 1.0 || pickup.origin.xy().distance(target.xy()) > MAGNET_RADIUS {
                continue;
            }
            pickup.pull_speed = 15.0;
        }

        let offset = target - transform.translation;
        let distance = offset.length();
        pickup.pull_speed = (pickup.pull_speed + PULL * dt).min(FASTEST);
        let travel = pickup.pull_speed * dt;
        if distance <= travel + COLLECT_RADIUS {
            match pickup.reward {
                Reward::Experience(amount) => xp.amount = xp.amount.saturating_add(amount),
                Reward::Money(amount) => {
                    let worth = items.as_mut().map_or(amount, |items| items.gold(amount));
                    money.0 = money.0.saturating_add(worth);
                }
            }
            commands.entity(entity).despawn();
        } else {
            transform.translation += offset * (travel / distance);
            orb.flight = offset * (pickup.pull_speed / distance);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn both_enemy_rewards_wait_for_the_player_and_are_collected_once() {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(50));
        app.insert_resource(time)
            .insert_resource(crate::rendering::no_looks())
            .add_message::<EnemyKilledMessage>()
            .add_systems(Update, (spawn_pickups, collect_pickups).chain());

        let player = app
            .world_mut()
            .spawn((
                Player,
                Health::new(100),
                XP::new(0),
                Money::default(),
                Transform::from_xyz(80.0, 0.0, world_z::PLAYER),
            ))
            .id();
        let enemy = app
            .world_mut()
            .spawn((Enemy, XP::new(55), Money(10), Transform::default()))
            .id();
        app.world_mut().write_message(EnemyKilledMessage(enemy));

        for _ in 0..10 {
            app.update();
        }
        let world = app.world_mut();
        let mut pickups = world.query::<&Pickup>();
        assert_eq!(pickups.iter(world).count(), 4);
        assert_eq!(world.get::<XP>(player).unwrap().amount, 0);
        assert_eq!(world.get::<Money>(player).unwrap().0, 0);

        world.get_mut::<Transform>(player).unwrap().translation.x = 15.0;
        for _ in 0..20 {
            app.update();
        }
        let world = app.world();
        assert_eq!(pickups.iter(world).count(), 0);
        assert_eq!(world.get::<XP>(player).unwrap().amount, 55);
        assert_eq!(world.get::<Money>(player).unwrap().0, 10);
    }

    #[test]
    fn splitting_experience_never_loses_any() {
        for amount in [0, 1, 2, 3, 50, 55, 99, 100, 255, 1500] {
            assert_eq!(pieces(amount).sum::<u32>(), amount);
            assert!(pieces(amount).all(|piece| piece > 0));
        }
    }
}

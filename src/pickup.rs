use bevy::{light::NotShadowCaster, prelude::*};

use crate::{
    enemy::Enemy,
    floor::EnemyKilledMessage,
    layers::world_z,
    player::Player,
    rendering::{orb_material, OrbMaterial},
    stats::{Health, Money, XP},
};

const MAGNET_RADIUS: f32 = 23.0;
const COLLECT_RADIUS: f32 = 1.35;
const BURST_TIME: f32 = 0.24;
const ORB_HEIGHT: f32 = 2.8;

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

#[derive(Resource)]
pub(crate) struct PickupVisuals {
    sphere: Handle<Mesh>,
    experience: Handle<OrbMaterial>,
    money: Handle<OrbMaterial>,
}

pub(crate) fn setup_pickups(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<OrbMaterial>>,
) {
    commands.insert_resource(PickupVisuals {
        sphere: meshes.add(Sphere::new(1.0).mesh().uv(16, 10)),
        experience: materials.add(orb_material(Color::srgb(0.26, 0.85, 0.58), 5.0, 13.0, 0.30)),
        money: materials.add(orb_material(Color::srgb(1.0, 0.66, 0.20), 8.0, 8.0, 0.58)),
    });
}

pub(crate) fn spawn_pickups(
    mut commands: Commands,
    mut kills: MessageReader<EnemyKilledMessage>,
    enemies: Query<(&Transform, &XP, Option<&Money>), With<Enemy>>,
    visuals: Res<PickupVisuals>,
) {
    for kill in kills.read() {
        let Ok((enemy, xp, money)) = enemies.get(kill.0) else {
            continue;
        };
        let origin = enemy.translation.xy().extend(world_z::MAP + ORB_HEIGHT);
        let rewards = [
            (
                Reward::Experience(xp.amount),
                Vec2::new(-2.2, 1.25),
                0.88,
                &visuals.experience,
            ),
            (
                Reward::Money(money.map_or(0, |money| money.0)),
                Vec2::new(2.2, -1.25),
                0.76,
                &visuals.money,
            ),
        ];

        for (reward, scatter, radius, material) in rewards {
            if matches!(reward, Reward::Experience(0) | Reward::Money(0)) {
                continue;
            }

            commands.spawn((
                Pickup {
                    reward,
                    origin,
                    scatter,
                    age: 0.0,
                    pull_speed: 0.0,
                },
                Transform::from_translation(origin).with_scale(Vec3::splat(radius)),
                Mesh3d(visuals.sphere.clone()),
                MeshMaterial3d(material.clone()),
                NotShadowCaster,
            ));
        }
    }
}

pub(crate) fn collect_pickups(
    mut commands: Commands,
    time: Res<Time>,
    mut players: Query<(&Transform, &Health, &mut XP, &mut Money), (With<Player>, Without<Pickup>)>,
    mut pickups: Query<(Entity, &mut Transform, &mut Pickup), Without<Player>>,
) {
    let Ok((player, health, mut xp, mut money)) = players.single_mut() else {
        return;
    };
    if health.current == 0 {
        return;
    }

    let target = player.translation;
    let dt = time.delta_secs();
    for (entity, mut transform, mut pickup) in &mut pickups {
        if pickup.pull_speed == 0.0 {
            pickup.age += dt;
            let burst = (pickup.age / BURST_TIME).min(1.0);
            let bob = if burst < 1.0 {
                1.25 * (burst * std::f32::consts::PI).sin()
            } else {
                0.35 * ((pickup.age - BURST_TIME) * 5.0).sin()
            };
            transform.translation =
                pickup.origin + (pickup.scatter * (1.0 - (1.0 - burst).powi(2))).extend(bob);

            if burst < 1.0 || transform.translation.xy().distance(target.xy()) > MAGNET_RADIUS {
                continue;
            }
            pickup.pull_speed = 15.0;
        }

        let offset = target - transform.translation;
        let distance = offset.length();
        pickup.pull_speed = (pickup.pull_speed + 130.0 * dt).min(85.0);
        let travel = pickup.pull_speed * dt;
        if distance <= travel + COLLECT_RADIUS {
            match pickup.reward {
                Reward::Experience(amount) => xp.amount = xp.amount.saturating_add(amount),
                Reward::Money(amount) => money.0 = money.0.saturating_add(amount),
            }
            commands.entity(entity).despawn();
        } else {
            transform.translation += offset * (travel / distance);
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
            .insert_resource(PickupVisuals {
                sphere: default(),
                experience: default(),
                money: default(),
            })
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
        assert_eq!(pickups.iter(world).count(), 2);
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
}

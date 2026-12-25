use bevy::{light::NotShadowCaster, prelude::*};

use crate::{
    animation::PoseStyle,
    layers::world_z,
    manifest::AttackData,
    map::generation::MapResource,
    movement::easing::EaseTo,
    player::{Player, PlayerHit},
    rendering::{toon_material, ToonMaterial, ToonRamp},
    stats::{Cooldown, Damage, Health, MovementSpeed},
};

use super::{
    facing, pursue, state_machine::closest_point_on_segment, step_on_floor, PLAYER_BODY_RADIUS,
};

const AIM_TIME: f32 = 0.42;
pub(super) const EYE_NOTICE_DISTANCE: f32 = 72.0;
const FIRE_DISTANCE: f32 = 48.0;
const RETREAT_DISTANCE: f32 = 19.0;
const BOLT_RADIUS: f32 = 1.65;
const BOLT_HEIGHT: f32 = 5.0;

#[derive(Component)]
pub(super) struct EyeAttack {
    aim: Option<(Timer, Vec2)>,
    speed: f32,
    duration: f32,
}

impl EyeAttack {
    pub(super) fn charge(&self, style: PoseStyle) -> f32 {
        self.aim.as_ref().map_or(0.0, |(timer, _)| style.fraction(timer))
    }

    pub(super) fn is_aiming(&self) -> bool {
        self.aim.is_some()
    }

    pub fn new(attack: &AttackData) -> Self {
        let (speed, duration) = match attack {
            AttackData::Ranged { velocity, duration } => (*velocity, *duration),
            _ => (48.0, 1.1),
        };
        Self {
            aim: None,
            speed,
            duration,
        }
    }
}

#[derive(Component)]
pub(crate) struct EyeBolt {
    velocity: Vec2,
    remaining: f32,
    damage: Damage,
}

impl EyeBolt {
    pub(crate) fn spawn(
        commands: &mut Commands,
        from: Vec2,
        direction: Vec2,
        speed: f32,
        duration: f32,
        damage: Damage,
    ) {
        commands.spawn((
            Self {
                velocity: direction * speed,
                remaining: duration,
                damage,
            },
            Transform::from_translation(from.extend(world_z::MAP + BOLT_HEIGHT))
                .with_rotation(Quat::from_rotation_z(direction.to_angle())),
        ));
    }
}

pub(super) fn aim_and_shoot(
    players: Query<(&Transform, &Health), (With<Player>, Without<EyeAttack>)>,
    mut eyes: Query<
        (
            &mut Transform,
            &Health,
            &MovementSpeed,
            &Damage,
            &mut Cooldown,
            &mut EyeAttack,
            Has<EaseTo>,
            Has<super::Knockup>,
            Has<super::Elite>,
        ),
        Without<Player>,
    >,
    time: Res<Time>,
    map: Res<MapResource>,
    mut commands: Commands,
) {
    let Ok((player, health)) = players.single() else {
        return;
    };
    if health.current == 0 {
        return;
    }
    let target = player.translation.xy();

    for (
        mut transform,
        health,
        speed,
        damage,
        mut cooldown,
        mut attack,
        knocked_back,
        airborne,
        elite,
    ) in &mut eyes
    {
        if health.current == 0 || knocked_back || airborne {
            if attack.aim.take().is_some() {
                cooldown.reset();
            }
            continue;
        }
        let from = transform.translation.xy();
        if let Some((timer, direction)) = &mut attack.aim {
            if timer.tick(time.delta()).is_finished() {
                let direction = *direction;
                let angles: &[f32] = if elite { &[-0.32, 0.0, 0.32] } else { &[0.0] };
                for &angle in angles {
                    EyeBolt::spawn(
                        &mut commands,
                        from,
                        Vec2::from_angle(angle).rotate(direction),
                        attack.speed,
                        attack.duration,
                        *damage,
                    );
                }
                attack.aim = None;
                cooldown.reset();
            }
            continue;
        }

        let offset = target - from;
        let distance = offset.length();
        if distance > EYE_NOTICE_DISTANCE {
            continue;
        }
        let Some(direction) = offset.try_normalize() else {
            continue;
        };
        let travel = speed.speed as f32 * time.delta_secs();
        transform.rotation = facing(direction);
        let clear_shot = map.clip_player_move(from, target) == target;
        if distance <= FIRE_DISTANCE && cooldown.is_ready() && clear_shot {
            attack.aim = Some((Timer::from_seconds(AIM_TIME, TimerMode::Once), direction));
        } else if distance < RETREAT_DISTANCE {
            step_on_floor(&mut transform, &map, -direction * travel);
        } else if distance > FIRE_DISTANCE || !clear_shot {
            let stop = if clear_shot {
                FIRE_DISTANCE - 2.0
            } else {
                RETREAT_DISTANCE
            };
            pursue(&mut transform, &map, offset, travel, stop);
        }
    }
}

pub(super) fn update_bolts(
    mut players: Query<(&Transform, &mut Health), (With<Player>, Without<EyeBolt>)>,
    mut bolts: Query<(Entity, &mut Transform, &mut EyeBolt), Without<Player>>,
    map: Res<MapResource>,
    time: Res<Time>,
    mut hits: MessageWriter<PlayerHit>,
    mut commands: Commands,
) {
    let Ok((player, mut health)) = players.single_mut() else {
        for (entity, ..) in &bolts {
            commands.entity(entity).despawn();
        }
        return;
    };
    let target = player.translation.xy();
    // A whole spread at point-blank range hurts once, like a single bolt.
    let mut hurt = false;
    for (entity, mut transform, mut bolt) in &mut bolts {
        let from = transform.translation.xy();
        let delta = time.delta_secs().min(bolt.remaining);
        let intended = from + bolt.velocity * delta;
        let to = map.clip_player_move(from, intended);
        let closest = closest_point_on_segment(from, to, target);
        // Smoke lets it fly on.
        if !health.safe
            && closest.distance_squared(target) <= (BOLT_RADIUS + PLAYER_BODY_RADIUS).powi(2)
            && map.clip_player_move(closest, target) == target
        {
            if !hurt {
                let lost = health.damage(&bolt.damage);
                if lost > 0 {
                    hits.write(PlayerHit(lost));
                }
                hurt = true;
            }
            commands.entity(entity).despawn();
            continue;
        }

        bolt.remaining -= delta;
        if bolt.remaining <= 0.0 || to != intended {
            commands.entity(entity).despawn();
        } else {
            transform.translation = to.extend(transform.translation.z);
        }
    }
}

pub(super) fn attach_bolt_visuals(
    bolts: Query<Entity, Added<EyeBolt>>,
    mut kit: Local<Option<(Handle<Mesh>, Handle<ToonMaterial>)>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    mut commands: Commands,
) {
    for entity in &bolts {
        let (mesh, material) = kit.get_or_insert_with(|| {
            (
                meshes.add(Sphere::new(BOLT_RADIUS).mesh().uv(12, 8)),
                materials.add(toon_material(ToonRamp::CrimsonEdge)),
            )
        });
        commands.entity(entity).insert((
            crate::rendering::lights::PixelLight {
                color: |c| c.lights.eye_shot,
                toward: None,
                radius: 12.0,
                intensity: 1.0,
            },
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            NotShadowCaster,
        ));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::map::map::{Map, Room};

    fn test_app() -> App {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(50));
        app.insert_resource(time)
            .insert_resource(MapResource::new(Map {
                rooms: vec![Room::new(IVec2::ZERO, 5)],
                bridges: vec![],
            }))
            .add_message::<PlayerHit>()
            .add_systems(Update, (aim_and_shoot, update_bolts).chain());
        app
    }

    #[test]
    fn elite_spread_keeps_the_aimed_shot_between_two_flanking_bolts() {
        let mut app = test_app();
        app.world_mut().spawn((
            Player,
            Transform::from_xyz(0.0, 30.0, 0.0),
            Health::new(100),
        ));
        app.world_mut().spawn((
            crate::enemy::Elite,
            EyeAttack {
                aim: Some((Timer::from_seconds(0.04, TimerMode::Once), Vec2::Y)),
                speed: 48.0,
                duration: 1.1,
            },
            Transform::default(),
            Health::new(180),
            MovementSpeed::new(30),
            Damage::new(15),
            Cooldown::new(800),
        ));
        app.update();
        let mut query = app.world_mut().query::<&EyeBolt>();
        let mut xs: Vec<_> = query
            .iter(app.world())
            .map(|bolt| bolt.velocity.x)
            .collect();
        xs.sort_by(f32::total_cmp);
        assert_eq!(xs.len(), 3);
        assert!(xs[0] < 0.0 && xs[1] == 0.0 && xs[2] == -xs[0]);
    }

    #[test]
    fn eye_approaches_from_beyond_melee_notice_range() {
        let mut app = test_app();
        app.world_mut().spawn((
            Player,
            Transform::from_xyz(0.0, 30.0, 0.0),
            Health::new(100),
        ));
        let eye = app
            .world_mut()
            .spawn((
                EyeAttack {
                    aim: None,
                    speed: 48.0,
                    duration: 1.1,
                },
                Transform::from_xyz(0.0, -30.0, 0.0),
                Health::new(60),
                MovementSpeed::new(30),
                Damage::new(15),
                Cooldown::new(1050),
            ))
            .id();

        app.update();
        assert!(app.world().get::<Transform>(eye).unwrap().translation.y > -30.0);
        assert!(!app.world().get::<EyeAttack>(eye).unwrap().is_aiming());
    }

    #[test]
    fn eye_telegraphs_a_straight_shot_that_can_be_dodged() {
        for sidestep in [0.0, 10.0] {
            let mut app = test_app();
            let player = app
                .world_mut()
                .spawn((Player, Transform::default(), Health::new(100)))
                .id();
            let mut cooldown = Cooldown::new(1050);
            cooldown.update(Duration::from_secs(2));
            let eye = app
                .world_mut()
                .spawn((
                    EyeAttack {
                        aim: None,
                        speed: 48.0,
                        duration: 1.1,
                    },
                    Transform::from_xyz(0.0, -28.0, 0.0),
                    Health::new(60),
                    MovementSpeed::new(30),
                    Damage::new(15),
                    cooldown,
                ))
                .id();

            app.update();
            assert!(matches!(
                app.world().get::<EyeAttack>(eye).unwrap().aim,
                Some((_, direction)) if direction == Vec2::Y
            ));
            app.world_mut()
                .get_mut::<Transform>(player)
                .unwrap()
                .translation
                .x = sidestep;
            for _ in 0..5 {
                app.update();
            }
            let mut bolts = app.world_mut().query::<&EyeBolt>();
            assert_eq!(bolts.iter(app.world()).count(), 0);

            for _ in 0..4 {
                app.update();
            }
            assert_eq!(bolts.single(app.world()).unwrap().velocity, Vec2::Y * 48.0);
            for _ in 0..15 {
                app.update();
            }
            assert_eq!(
                app.world().get::<Health>(player).unwrap().current,
                if sidestep == 0.0 { 85 } else { 100 }
            );
        }
    }

    #[test]
    fn pillar_stops_a_bolt_before_it_reaches_the_player() {
        let mut app = test_app();
        let player = app
            .world_mut()
            .spawn((
                Player,
                Transform::from_xyz(20.0, 5.0, 0.0),
                Health::new(100),
            ))
            .id();
        let bolt = app
            .world_mut()
            .spawn((
                EyeBolt {
                    velocity: Vec2::Y * 900.0,
                    remaining: 1.1,
                    damage: Damage::new(15),
                },
                Transform::from_xyz(20.0, -28.0, 0.0),
            ))
            .id();

        app.update();
        assert!(app.world().get::<EyeBolt>(bolt).is_none());
        assert_eq!(app.world().get::<Health>(player).unwrap().current, 100);
    }
}

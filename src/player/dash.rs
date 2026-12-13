use bevy::{light::NotShadowCaster, prelude::*};

use crate::{
    attack::{Damageable, Lifetime},
    enemy::{closest_point_on_segment, BodyContact, HitFlash},
    helper::Shake,
    layers::world_z,
    map::generation::MapResource,
    movement::easing::EaseTo,
    rendering::{toon_material, ToonMaterial, ToonRamp},
    stats::{Damage, Health, Level, Revenge},
};

use super::Player;

const DASH_HIT_RADIUS: f32 = 4.0;

#[derive(Component)]
pub(crate) struct DashStrike {
    previous: Vec2,
    trail_at: Vec2,
    damage: Damage,
    hit: Vec<Entity>,
}

impl DashStrike {
    pub fn new(start: Vec2, damage: Damage) -> Self {
        Self {
            previous: start,
            trail_at: start,
            damage,
            hit: Vec::new(),
        }
    }
}

#[derive(Component)]
pub(crate) struct DashAfterimage;

pub(crate) fn update_dash_strike(
    mut players: Query<
        (
            Entity,
            &Transform,
            &mut DashStrike,
            Option<&mut Revenge>,
            Option<&Level>,
            Has<EaseTo>,
        ),
        With<Player>,
    >,
    mut targets: Query<
        (Entity, &Transform, &mut Health, &BodyContact),
        (With<Damageable>, Without<Player>),
    >,
    mut camera_shake: Query<&mut Shake>,
    map: Res<MapResource>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    mut trail: Local<Option<(Handle<Mesh>, Handle<ToonMaterial>)>>,
    mut commands: Commands,
) {
    for (player, transform, mut dash, mut revenge, level, moving) in &mut players {
        let end = transform.translation.truncate();
        if dash.previous != end {
            for (entity, target, mut health, contact) in &mut targets {
                if health.current == 0 || dash.hit.contains(&entity) {
                    continue;
                }
                let position = target.translation.truncate();
                let closest = closest_point_on_segment(dash.previous, end, position);
                if position.distance_squared(closest) > (DASH_HIT_RADIUS + contact.radius()).powi(2)
                    || map.clip_player_move(closest, position) != position
                {
                    continue;
                }
                let lost = health.damage(&dash.damage);
                dash.hit.push(entity);
                if let Ok(mut shake) = camera_shake.single_mut() {
                    shake.add_damage(lost, level.map_or(1, |level| level.level));
                }
                if let Some(revenge) = revenge.as_deref_mut() {
                    revenge.record_damage(lost);
                }
                commands.entity(entity).try_insert(HitFlash {
                    timer: Timer::from_seconds(0.13, TimerMode::Once),
                    critical: false,
                });
            }

            if dash.trail_at.distance_squared(end) >= 16.0 || !moving {
                let (mesh, material) = trail.get_or_insert_with(|| {
                    (
                        meshes.add(Sphere::new(1.0).mesh().uv(10, 6)),
                        materials.add(toon_material(ToonRamp::Ice)),
                    )
                });
                let segment = end - dash.trail_at;
                commands.spawn((
                    DashAfterimage,
                    Lifetime(Timer::from_seconds(0.16, TimerMode::Once)),
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::from_translation(
                        dash.trail_at.midpoint(end).extend(world_z::MAP + 2.0),
                    )
                    .with_rotation(Quat::from_rotation_z(segment.to_angle()))
                    .with_scale(Vec3::new(segment.length() * 0.6, 2.2, 1.6)),
                    NotShadowCaster,
                ));
                dash.trail_at = end;
            }
            dash.previous = end;
        }
        if !moving {
            commands.entity(player).remove::<DashStrike>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dash_hits_several_targets_once_along_its_traveled_path() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<ToonMaterial>>()
            .init_resource::<MapResource>()
            .add_systems(Update, update_dash_strike);
        let camera = app.world_mut().spawn(Shake::default()).id();
        let player = app
            .world_mut()
            .spawn((
                Player,
                Transform::from_xyz(10.0, 0.0, 0.0),
                DashStrike::new(Vec2::ZERO, Damage::new(20)),
                EaseTo::new(
                    Vec2::new(20.0, 0.0),
                    crate::movement::easing::EaseFunction::EaseOutQuad,
                    0.5,
                ),
            ))
            .id();
        let targets = [
            Vec2::new(8.0, 0.0),
            Vec2::new(15.0, 0.0),
            Vec2::new(15.0, 10.0),
        ]
        .map(|position| {
            app.world_mut()
                .spawn((
                    Damageable,
                    Transform::from_translation(position.extend(0.0)),
                    BodyContact::new(2.0, 5),
                    Health::new(100),
                ))
                .id()
        });

        app.update();
        app.world_mut()
            .get_mut::<Transform>(player)
            .unwrap()
            .translation
            .x = 20.0;
        app.world_mut().entity_mut(player).remove::<EaseTo>();
        app.update();

        assert_eq!(
            targets.map(|entity| app.world().get::<Health>(entity).unwrap().current),
            [80, 80, 100]
        );
        assert!(app.world().get::<DashStrike>(player).is_none());
        let mut expected = Shake::default();
        expected.add_damage(40, 1);
        assert_eq!(
            app.world().get::<Shake>(camera).unwrap().offset(),
            expected.offset()
        );
    }
}

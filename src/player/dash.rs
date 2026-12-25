use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    attack::Damageable,
    enemy::{closest_point_on_segment, BodyContact, HitFlash},
    helper::Shake,
    map::generation::MapResource,
    movement::easing::EaseTo,
    rendering::impact::Impact,
    stats::{Blade, Damage, Health, Level, Revenge},
};

use super::Player;

const DASH_HIT_RADIUS: f32 = 4.0;

#[derive(Component)]
pub(crate) struct DashStrike {
    previous: Vec2,
    damage: Damage,
    hit: Vec<Entity>,
}

impl DashStrike {
    pub fn new(start: Vec2, damage: Damage) -> Self {
        Self {
            previous: start,
            damage,
            hit: Vec::new(),
        }
    }
}

/// Blue lightning falls on someone he dashed through, after a short wait.
#[derive(Message, Clone, Copy)]
pub(crate) struct BoltStrike {
    pub at: Vec3,
    pub wait: f32,
}

/// They fall one after the other, in the order he passed them.
const STRIKE_GAP: f32 = 0.05;

/// What a bolt does to one enemy: damage, Rage, sparks and a kick of the camera.
#[derive(SystemParam)]
pub(crate) struct Lightning<'w, 's> {
    shake: Query<'w, 's, &'static mut Shake>,
    strikes: MessageWriter<'w, BoltStrike>,
    commands: Commands<'w, 's>,
}

impl Lightning<'_, '_> {
    /// Only to be seen, it hits nobody.
    pub fn flash(&mut self, bolt: BoltStrike) {
        self.strikes.write(bolt);
    }

    pub fn strike(
        &mut self,
        (entity, target, health, contact): (Entity, &Transform, &mut Health, &BodyContact),
        (damage, basic, level, mut revenge): (
            &Damage,
            Option<&Damage>,
            Option<&Level>,
            Option<&mut Revenge>,
        ),
        way: Vec2,
        wait: f32,
    ) {
        let at = target.translation + Vec3::Z * contact.radius();
        let lost = health.damage(damage);
        self.strikes.write(BoltStrike { at, wait });
        if lost == 0 {
            return;
        }
        if let Ok(mut shake) = self.shake.single_mut() {
            shake.add_damage(Shake::weigh(lost, basic), level.map_or(1, |level| level.level));
        }
        if let Some(revenge) = revenge.as_deref_mut() {
            revenge.record(lost, basic.unwrap_or(damage), Blade::Blue);
        }
        self.commands.entity(entity).try_insert(HitFlash {
            timer: Timer::from_seconds(0.13, TimerMode::Once),
            critical: false,
        });
        Impact::spawn(
            &mut self.commands,
            Some(entity),
            at,
            way,
            contact.radius(),
            if revenge.is_some_and(|r| r.active) {
                |c| c.both_blades.sparks
            } else {
                |c| c.blue_blade.sparks
            },
            false,
        );
    }
}

pub(crate) fn update_dash_strike(
    mut players: Query<
        (
            Entity,
            &Transform,
            &mut DashStrike,
            Option<&mut Revenge>,
            Option<&Level>,
            Option<&Damage>,
            Has<EaseTo>,
        ),
        With<Player>,
    >,
    mut targets: Query<
        (Entity, &Transform, &mut Health, &BodyContact),
        (With<Damageable>, Without<Player>),
    >,
    map: Res<MapResource>,
    mut lightning: Lightning,
) {
    for (player, transform, mut dash, mut revenge, level, basic, moving) in &mut players {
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
                let wait = STRIKE_GAP * dash.hit.len() as f32;
                dash.hit.push(entity);
                lightning.strike(
                    (entity, target, &mut health, contact),
                    (&dash.damage, basic, level, revenge.as_deref_mut()),
                    (position - closest)
                        .try_normalize()
                        .unwrap_or_else(|| (end - dash.previous).normalize_or_zero()),
                    wait,
                );
            }

            dash.previous = end;
        }
        if !moving {
            lightning.commands.entity(player).remove::<DashStrike>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dash_hits_several_targets_once_along_its_traveled_path() {
        let mut app = App::new();
        app.init_resource::<MapResource>()
            .add_message::<BoltStrike>()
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
                    EaseFunction::QuadraticOut,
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
        let mut impacts = app.world_mut().query::<&Impact>();
        assert_eq!(impacts.iter(app.world()).count(), 2);
        let mut strikes = app.world_mut().resource_mut::<Messages<BoltStrike>>();
        let waits: Vec<f32> = strikes.drain().map(|strike| strike.wait).collect();
        assert_eq!(waits, [0.0, STRIKE_GAP]);
        let mut expected = Shake::default();
        expected.add_damage(40, 1);
        assert_eq!(
            app.world().get::<Shake>(camera).unwrap().offset(),
            expected.offset()
        );
    }
}

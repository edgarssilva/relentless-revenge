use bevy::{
    math::Vec3Swizzles,
    prelude::{Commands, Component, Entity, Has, Query, Res, Transform, Vec2},
    time::Time,
};

use crate::{
    map::generation::{MapResource, TILE_SIZE},
    player::Player,
};

#[allow(dead_code)]
pub enum EaseFunction {
    Dash,
    EaseInSine,
    EaseOutSine,
    EaseInOutSine,
    EaseInQuad,
    EaseOutQuad,
    EaseInOutQuad,
    EaseInCubic,
    EaseOutCubic,
    EaseInOutCubic,
    EaseInQuart,
    EaseOutQuart,
    EaseInOutQuart,
    EaseInQuint,
    EaseOutQuint,
    EaseInOutQuint,
    EaseInExpo,
    EaseOutExpo,
    EaseInOutExpo,
    EaseInCirc,
    EaseOutCirc,
    EaseInOutCirc,
    EaseInBack,
    EaseOutBack,
    EaseInOutBack,
    EaseInElastic,
    EaseOutElastic,
    EaseInOutElastic,
    EaseInBounce,
    EaseOutBounce,
    EaseInOutBounce,
}

#[derive(Component)]
pub struct EaseTo {
    pub position: Vec2,
    pub function: EaseFunction,
    pub duration: f32,
    pub(crate) elapsed: f32,
    pub(crate) start: Option<Vec2>,
    crosses_gaps: bool,
}

impl EaseTo {
    pub fn new(position: Vec2, function: EaseFunction, duration: f32) -> Self {
        Self {
            position,
            function,
            duration,
            elapsed: 0.0,
            start: None,
            crosses_gaps: false,
        }
    }

    pub fn across_gaps(mut self) -> Self {
        self.crosses_gaps = true;
        self
    }
}

pub fn ease_to_position(
    mut query: Query<(&mut Transform, &mut EaseTo, Entity, Has<Player>)>,
    time: Res<Time>,
    map: Res<MapResource>,
    mut commands: Commands,
) {
    for (mut transform, mut ease, entity, is_player) in query.iter_mut() {
        if ease.start.is_none() {
            let start = transform.translation.xy();
            if is_player && ease.crosses_gaps {
                let requested_distance = start.distance(ease.position);
                let landing = clip_player_ease(&map, start, ease.position, true);
                let actual_distance = start.distance(landing);
                if actual_distance <= 0.015 {
                    commands.entity(entity).remove::<EaseTo>();
                    continue;
                }
                ease.duration *= actual_distance / requested_distance;
                ease.position = landing;
            }
            ease.start = Some(start);
        }

        ease.elapsed += time.delta_secs();
        let percentage = (ease.elapsed / ease.duration).min(1.0);
        let start = ease
            .start
            .unwrap()
            .lerp(ease.position, ease_function(percentage, &ease.function));

        // The dash's last few frames settle in place. Keep its animation clock
        // running even when the remaining travel falls below the snap threshold.
        let reached = percentage >= 1.0
            || (!matches!(ease.function, EaseFunction::Dash)
                && start.distance(ease.position) < 0.015);
        let target = if reached { ease.position } else { start };
        // Knocked back enemies stop at the edge too. Off the stone nobody could reach them.
        let end = if !ease.crosses_gaps {
            clip_player_ease(&map, transform.translation.xy(), target, false)
        } else {
            target
        };
        transform.translation = end.extend(transform.translation.z);
        if reached || end != target {
            commands.entity(entity).remove::<EaseTo>();
        }
    }
}

pub(crate) fn clip_player_ease(map: &MapResource, from: Vec2, to: Vec2, crosses_gaps: bool) -> Vec2 {
    let end = map.clip_player_move(from, to);
    let steps = (from.distance(end) / (TILE_SIZE / 4.0)).ceil() as u32;
    let mut last_walkable = from;
    for step in 1..=steps {
        let point = from.lerp(end, step as f32 / steps as f32);
        if map.get_aprox_tile(&point).is_some_and(|tile| tile.walkable) {
            last_walkable = point;
        } else if !crosses_gaps {
            break;
        }
    }
    last_walkable
}

fn ease_function(x: f32, function: &EaseFunction) -> f32 {
    match function {
        // Match the Dash clip in hero.blend. Plant through frame 20, travel
        // in sixteen frames, then hold the follow-through at the destination.
        EaseFunction::Dash => {
            let t = ((x * 60.0 - 20.0) / 16.0).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        }
        EaseFunction::EaseInSine => ease_in_sine(x),
        EaseFunction::EaseOutSine => ease_out_sine(x),
        EaseFunction::EaseInOutSine => ease_in_out_sine(x),
        EaseFunction::EaseInQuad => ease_in_quad(x),
        EaseFunction::EaseOutQuad => ease_out_quad(x),
        EaseFunction::EaseInOutQuad => ease_in_out_quad(x),
        EaseFunction::EaseInCubic => ease_in_cubic(x),
        EaseFunction::EaseOutCubic => ease_out_cubic(x),
        EaseFunction::EaseInOutCubic => ease_in_out_cubic(x),
        EaseFunction::EaseInQuart => ease_in_quart(x),
        EaseFunction::EaseOutQuart => ease_out_quart(x),
        EaseFunction::EaseInOutQuart => ease_in_out_quart(x),
        EaseFunction::EaseInQuint => ease_in_quint(x),
        EaseFunction::EaseOutQuint => ease_out_quint(x),
        EaseFunction::EaseInOutQuint => ease_in_out_quint(x),
        EaseFunction::EaseInExpo => ease_in_expo(x),
        EaseFunction::EaseOutExpo => ease_out_expo(x),
        EaseFunction::EaseInOutExpo => ease_in_out_expo(x),
        EaseFunction::EaseInCirc => ease_in_circ(x),
        EaseFunction::EaseOutCirc => ease_out_circ(x),
        EaseFunction::EaseInOutCirc => ease_in_out_circ(x),
        EaseFunction::EaseInBack => ease_in_back(x),
        EaseFunction::EaseOutBack => ease_out_back(x),
        EaseFunction::EaseInOutBack => ease_in_out_back(x),
        EaseFunction::EaseInElastic => ease_in_elastic(x),
        EaseFunction::EaseOutElastic => ease_out_elastic(x),
        EaseFunction::EaseInOutElastic => ease_in_out_elastic(x),
        EaseFunction::EaseInBounce => ease_in_bounce(x),
        EaseFunction::EaseOutBounce => ease_out_bounce(x),
        EaseFunction::EaseInOutBounce => ease_in_out_bounce(x),
    }
}

fn ease_in_sine(x: f32) -> f32 {
    1. - (1. - x).cos()
}

fn ease_out_sine(x: f32) -> f32 {
    x.sin()
}

fn ease_in_out_sine(x: f32) -> f32 {
    -(0.5 * (x * std::f32::consts::PI - 0.5).cos())
}

fn ease_in_quad(x: f32) -> f32 {
    x * x
}

fn ease_out_quad(x: f32) -> f32 {
    1. - (1. - x) * (1. - x)
}

fn ease_in_out_quad(x: f32) -> f32 {
    if x < 0.5 {
        2. * x * x
    } else {
        1. - (-2. * x + 2.).powi(2) / 2.
    }
}

fn ease_in_cubic(x: f32) -> f32 {
    x * x * x
}

fn ease_out_cubic(x: f32) -> f32 {
    1. - (1. - x).powi(3)
}

fn ease_in_out_cubic(x: f32) -> f32 {
    if x < 0.5 {
        4. * x * x * x
    } else {
        1. - (-2. * x + 2.).powi(3) / 2.
    }
}

fn ease_in_quart(x: f32) -> f32 {
    x * x * x * x
}

fn ease_out_quart(x: f32) -> f32 {
    1. - (1. - x).powi(4)
}

fn ease_in_out_quart(x: f32) -> f32 {
    if x < 0.5 {
        8. * x * x * x * x
    } else {
        1. - (-2. * x + 2.).powi(4) / 2.
    }
}

fn ease_in_quint(x: f32) -> f32 {
    x * x * x * x * x
}

fn ease_out_quint(x: f32) -> f32 {
    1. - (1. - x).powi(5)
}

fn ease_in_out_quint(x: f32) -> f32 {
    if x < 0.5 {
        16. * x * x * x * x * x
    } else {
        1. - (-2. * x + 2.).powi(5) / 2.
    }
}

fn ease_in_expo(x: f32) -> f32 {
    if x == 0. {
        0.
    } else {
        2f32.powf(10. * x - 10.)
    }
}

fn ease_out_expo(x: f32) -> f32 {
    if x == 1. {
        1.
    } else {
        1. - 2f32.powf(-10. * x)
    }
}

fn ease_in_out_expo(x: f32) -> f32 {
    if x == 0. {
        0.
    } else if x == 1. {
        1.
    } else if x < 0.5 {
        2f32.powf(20. * x - 10.) / 2.
    } else {
        (2. - 2f32.powf(-20. * x + 10.)) / 2.
    }
}

fn ease_in_circ(x: f32) -> f32 {
    1. - (1. - x * x).sqrt()
}

fn ease_out_circ(x: f32) -> f32 {
    (1. - (1. - x).powi(2)).sqrt()
}

fn ease_in_out_circ(x: f32) -> f32 {
    if x < 0.5 {
        (1. - (1. - 2. * x).powi(2)).sqrt() / 2.
    } else {
        (1. + (2. * x - 1.).powi(2)).sqrt() / 2.
    }
}

fn ease_in_back(x: f32) -> f32 {
    2.70158 * x * x * x - 1.70158 * x * x
}

fn ease_out_back(x: f32) -> f32 {
    1. - (2.70158 * (1. - x) * (1. - x) * (1. - x) - 1.70158 * (1. - x) * (1. - x))
}

fn ease_in_out_back(x: f32) -> f32 {
    if x < 0.5 {
        2. * (2.70158 * x * x * x - 1.70158 * x * x)
    } else {
        1. - 2. * (2.70158 * (1. - x) * (1. - x) * (1. - x) - 1.70158 * (1. - x) * (1. - x))
    }
}

fn ease_in_elastic(x: f32) -> f32 {
    if x == 0. {
        0.
    } else if x == 1. {
        1.
    } else {
        -(2f32.powf(10. * x - 10.)) * (2. * std::f32::consts::PI * (x - 0.1) / 0.4).sin()
    }
}

fn ease_out_elastic(x: f32) -> f32 {
    if x == 0. {
        0.
    } else if x == 1. {
        1.
    } else {
        2f32.powf(-10. * x) * (2. * std::f32::consts::PI * (x - 0.1) / 0.4).sin() + 1.
    }
}

fn ease_in_out_elastic(x: f32) -> f32 {
    if x == 0. {
        0.
    } else if x == 1. {
        1.
    } else if x < 0.5 {
        -(2f32.powf(20. * x - 10.)) * (2. * std::f32::consts::PI * (20. * x - 11.5) / 4.).sin() / 2.
    } else {
        2f32.powf(-20. * x + 10.) * (2. * std::f32::consts::PI * (20. * x - 11.5) / 4.).sin() / 2.
            + 1.
    }
}

fn ease_in_bounce(x: f32) -> f32 {
    1. - ease_out_bounce(1. - x)
}

fn ease_out_bounce(x: f32) -> f32 {
    if x < 4. / 11. {
        (121. * x * x) / 16.
    } else if x < 8. / 11. {
        (363. / 40. * x * x) - (99. / 10. * x) + 17. / 5.
    } else if x < 9. / 10. {
        (4356. / 361. * x * x) - (35442. / 1805. * x) + 16061. / 1805.
    } else {
        (54. / 5. * x * x) - (513. / 25. * x) + 268. / 25.
    }
}

fn ease_in_out_bounce(x: f32) -> f32 {
    if x < 0.5 {
        (1. - ease_out_bounce(1. - 2. * x)) / 2.
    } else {
        (1. + ease_out_bounce(2. * x - 1.)) / 2.
    }
}

// Ease in with time startvalue and change

#[cfg(test)]
mod tests {
    use bevy::math::IVec2;

    use super::*;
    use crate::map::map::{Map, Room};

    #[test]
    fn dash_loads_bursts_and_brakes_without_reversing() {
        let travel = |t| ease_function(t, &EaseFunction::Dash);
        assert_eq!(travel(0.0), 0.0);
        assert_eq!(travel(1.0), 1.0);
        assert_eq!(travel(20.0 / 60.0), 0.0);
        assert!((travel(28.0 / 60.0) - 0.5).abs() < 1e-5);
        assert_eq!(travel(36.0 / 60.0), 1.0);
        for frame in 1..=60 {
            assert!(travel(frame as f32 / 60.0) >= travel((frame - 1) as f32 / 60.0));
        }
    }

    #[test]
    fn a_knocked_back_enemy_stops_at_the_edge() {
        use std::time::Duration;

        use bevy::prelude::{App, Update};

        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(50));
        app.insert_resource(time)
            .insert_resource(MapResource::new(Map {
                rooms: vec![Room::new(IVec2::ZERO, 2)],
                bridges: vec![],
            }))
            .add_systems(Update, ease_to_position);
        let enemy = app
            .world_mut()
            .spawn((
                Transform::from_xyz(20.0, 0.0, 0.0),
                EaseTo::new(Vec2::new(40.0, 0.0), EaseFunction::EaseOutQuad, 0.2),
            ))
            .id();
        for _ in 0..5 {
            app.update();
        }
        let end = app.world().get::<Transform>(enemy).unwrap().translation.xy();
        assert!(end.x < 26.0);
        let map = app.world().resource::<MapResource>();
        assert!(map.get_aprox_tile(&end).is_some_and(|tile| tile.walkable));
    }

    #[test]
    fn clipped_dash_keeps_the_same_speed_over_a_shorter_distance() {
        use std::time::Duration;

        use bevy::prelude::{App, Update};

        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(50));
        app.insert_resource(time)
            .insert_resource(MapResource::new(Map {
                rooms: vec![Room::new(IVec2::ZERO, 2)],
                bridges: vec![],
            }))
            .add_systems(Update, ease_to_position);

        let player = app
            .world_mut()
            .spawn((
                Player,
                Transform::from_xyz(-20.0, 0.0, 0.0),
                EaseTo::new(Vec2::new(50.0, 0.0), EaseFunction::Dash, 0.48).across_gaps(),
            ))
            .id();
        app.update();

        let dash = app.world().get::<EaseTo>(player).unwrap();
        assert_eq!(dash.position, Vec2::new(22.5, 0.0));
        assert!((dash.duration - 0.48 * 42.5 / 70.0).abs() < 0.0001);

        let remaining = dash.duration - dash.elapsed;
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(remaining - 0.005));
        app.update();
        assert!(app.world().get::<EaseTo>(player).is_some());
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(6));
        app.update();
        assert!(app.world().get::<EaseTo>(player).is_none());
    }

    #[test]
    fn dashes_can_cross_gaps_but_attack_lunges_stay_on_the_platform() {
        let map = MapResource::new(Map {
            rooms: vec![Room::new(IVec2::ZERO, 2), Room::new(IVec2::new(8, 0), 2)],
            bridges: Vec::new(),
        });
        let from = Vec2::new(-20.0, 0.0);
        let to = Vec2::new(80.0, 0.0);

        assert_eq!(
            clip_player_ease(&map, from, to, false),
            Vec2::new(22.5, 0.0)
        );
        assert_eq!(clip_player_ease(&map, from, to, true), to);
        assert_eq!(
            clip_player_ease(&map, from, Vec2::new(50.0, 0.0), true),
            Vec2::new(22.5, 0.0)
        );
    }
}

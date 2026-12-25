use bevy::{math::Vec3Swizzles, prelude::*};

use crate::{
    map::generation::{MapResource, TILE_SIZE},
    player::Player,
};

/// How the way is spread over the time.
#[derive(Clone, Copy)]
pub enum Easing {
    /// Matches the Dash clip in hero.blend. Plant through frame 20, travel
    /// in sixteen frames, then hold the follow-through at the destination.
    Dash,
    Curve(EaseFunction),
}

impl From<EaseFunction> for Easing {
    fn from(function: EaseFunction) -> Self {
        Self::Curve(function)
    }
}

impl Easing {
    /// The dash clip has 60 frames. He leaves on the first of these and arrives on the second.
    const LEAVES: f32 = 20.0 / 60.0;
    const ARRIVES: f32 = 36.0 / 60.0;

    fn at(self, x: f32) -> f32 {
        match self {
            Self::Dash => EaseFunction::SmoothStep
                .sample_clamped((x - Self::LEAVES) / (Self::ARRIVES - Self::LEAVES)),
            Self::Curve(function) => function.sample_clamped(x),
        }
    }
}

#[derive(Component)]
pub struct EaseTo {
    pub position: Vec2,
    pub easing: Easing,
    pub duration: f32,
    pub(crate) elapsed: f32,
    pub(crate) start: Option<Vec2>,
    crosses_gaps: bool,
}

impl EaseTo {
    pub fn new(position: Vec2, easing: impl Into<Easing>, duration: f32) -> Self {
        Self {
            position,
            easing: easing.into(),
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

    /// Start part of the way in.
    pub fn skip(mut self, part: f32) -> Self {
        self.elapsed = self.duration * part;
        self
    }

    /// He is between the two ends of a dash, where he is only smoke.
    pub fn is_smoke(&self) -> bool {
        let part = self.elapsed / self.duration;
        self.start.is_some()
            && matches!(self.easing, Easing::Dash)
            && (Easing::LEAVES..Easing::ARRIVES).contains(&part)
    }

    /// How much of the pose after a dash is over, zero to one. None until he has arrived.
    pub fn landing(&self) -> Option<f32> {
        let arrived = self.elapsed / self.duration - Easing::ARRIVES;
        (self.start.is_some() && matches!(self.easing, Easing::Dash) && arrived >= 0.0)
            .then(|| arrived / (1.0 - Easing::ARRIVES))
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
                let shorter = actual_distance / requested_distance;
                ease.duration *= shorter;
                ease.elapsed *= shorter;
                ease.position = landing;
            }
            ease.start = Some(start);
        }

        ease.elapsed += time.delta_secs();
        let percentage = (ease.elapsed / ease.duration).min(1.0);
        let start = ease
            .start
            .unwrap()
            .lerp(ease.position, ease.easing.at(percentage));

        // The dash's last few frames settle in place. Keep its animation clock
        // running even when the remaining travel falls below the snap threshold.
        let reached = percentage >= 1.0
            || (!matches!(ease.easing, Easing::Dash)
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
        if map.get_tile_at_world_pos(&point).is_some_and(|tile| tile.walkable) {
            last_walkable = point;
        } else if !crosses_gaps {
            break;
        }
    }
    last_walkable
}

#[cfg(test)]
mod tests {
    use bevy::math::IVec2;

    use super::*;
    use crate::map::map::{Map, Room};

    #[test]
    fn dash_loads_bursts_and_brakes_without_reversing() {
        let travel = |t| Easing::Dash.at(t);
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
                EaseTo::new(Vec2::new(40.0, 0.0), EaseFunction::QuadraticOut, 0.2),
            ))
            .id();
        for _ in 0..5 {
            app.update();
        }
        let end = app.world().get::<Transform>(enemy).unwrap().translation.xy();
        assert!(end.x < 26.0);
        let map = app.world().resource::<MapResource>();
        assert!(map.get_tile_at_world_pos(&end).is_some_and(|tile| tile.walkable));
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
                EaseTo::new(Vec2::new(50.0, 0.0), Easing::Dash, 0.48).across_gaps(),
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

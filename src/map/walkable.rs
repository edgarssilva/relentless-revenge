use bevy::ecs::message::MessageWriter;
use bevy::math::{Vec2, Vec3Swizzles};
use bevy::prelude::{Has, Query, Res, ResMut, Resource, Time, With};
use bevy::transform::components::Transform;

use crate::floor::TriggerNextFloorMessage;
use crate::map::generation::MapResource;
use crate::player::Player;
use crate::{attack::RecoverPhase, controller::Controlled, movement::easing::EaseTo};
use crate::{state::State, stats::Health};

pub fn restrict_movement(
    mut controlled_query: Query<(
        &Controlled,
        &mut Transform,
        Option<&State>,
        Has<RecoverPhase>,
        Has<EaseTo>,
    )>,
    map_resource: Res<MapResource>,
) {
    let Ok((controlled, mut transform, state, recovering, easing)) = controlled_query.single_mut()
    else {
        return;
    };

    if let Some(move_to) = controlled.move_to {
        if (recovering && !easing) || state.is_none_or(|s| s.equals(State::Walking)) {
            let current_pos = transform.translation.xy();

            let try_move = |from, to| {
                let end = map_resource.clip_player_move(from, to);
                if map_resource
                    .get_aprox_tile(&end)
                    .is_some_and(|tile| tile.walkable)
                {
                    end
                } else {
                    from
                }
            };
            let direct = try_move(current_pos, move_to);
            let next = if direct == move_to {
                direct
            } else {
                let after_x = try_move(current_pos, Vec2::new(move_to.x, current_pos.y));
                try_move(after_x, Vec2::new(after_x.x, move_to.y))
            };
            transform.translation = next.extend(transform.translation.z);
        }
    }
}

const PORTAL_HOLD_SECONDS: f32 = 3.0;

#[derive(Default, Resource)]
pub(crate) struct PortalProgress {
    pub destination: Option<Vec2>,
    elapsed: f32,
    pub boss_locked: bool,
}

impl PortalProgress {
    pub fn new(destination: Option<Vec2>) -> Self {
        Self {
            destination,
            elapsed: 0.0,
            boss_locked: false,
        }
    }

    pub fn fraction(&self) -> f32 {
        self.elapsed / PORTAL_HOLD_SECONDS
    }
}

pub(crate) fn travel_through_portal(
    player_query: Query<(&Transform, &Health), With<Player>>,
    map: Res<MapResource>,
    mut portal: ResMut<PortalProgress>,
    delta: Res<Time>,
    mut level_writer: MessageWriter<TriggerNextFloorMessage>,
) {
    let (Some(destination), Ok((transform, health))) = (portal.destination, player_query.single())
    else {
        portal.elapsed = 0.0;
        return;
    };
    if portal.boss_locked
        || health.current == 0
        || !map
            .get_aprox_tile(&transform.translation.xy())
            .is_some_and(|tile| map.tile_to_world_2d(tile) == destination)
    {
        portal.elapsed = 0.0;
        return;
    }

    if portal.elapsed < PORTAL_HOLD_SECONDS {
        portal.elapsed = (portal.elapsed + delta.delta_secs()).min(PORTAL_HOLD_SECONDS);
        if portal.elapsed >= PORTAL_HOLD_SECONDS {
            level_writer.write(TriggerNextFloorMessage);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::prelude::*;

    use super::*;
    use crate::map::map::{Map, Room};

    #[test]
    fn exit_progress_resets_when_leaving_and_submits_once_when_full() {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs(1));
        app.insert_resource(time)
            .insert_resource(MapResource::new(Map {
                rooms: vec![Room::new(IVec2::ZERO, 3)],
                bridges: vec![],
            }))
            .insert_resource(PortalProgress::new(Some(Vec2::ZERO)))
            .add_message::<TriggerNextFloorMessage>()
            .add_systems(Update, travel_through_portal);
        let player = app
            .world_mut()
            .spawn((Player, Transform::default(), Health::new(100)))
            .id();

        app.world_mut().resource_mut::<PortalProgress>().boss_locked = true;
        for _ in 0..4 {
            app.update();
        }
        let requests = app.world().resource::<Messages<TriggerNextFloorMessage>>();
        assert_eq!(requests.get_cursor().read(requests).count(), 0);
        assert_eq!(app.world().resource::<PortalProgress>().fraction(), 0.0);
        app.world_mut().resource_mut::<PortalProgress>().boss_locked = false;

        app.update();
        assert_eq!(
            app.world().resource::<PortalProgress>().fraction(),
            1.0 / 3.0
        );
        app.world_mut()
            .get_mut::<Transform>(player)
            .unwrap()
            .translation
            .x = 10.0;
        app.update();
        assert_eq!(app.world().resource::<PortalProgress>().fraction(), 0.0);

        app.world_mut()
            .get_mut::<Transform>(player)
            .unwrap()
            .translation
            .x = 0.0;
        for _ in 0..4 {
            app.update();
        }
        let requests = app.world().resource::<Messages<TriggerNextFloorMessage>>();
        assert_eq!(requests.get_cursor().read(requests).count(), 1);
        assert_eq!(app.world().resource::<PortalProgress>().fraction(), 1.0);
    }
}

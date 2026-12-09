use bevy::ecs::message::MessageWriter;
use bevy::math::{Vec2, Vec3Swizzles};
use bevy::prelude::{Local, Query, Res, Time, With};
use bevy::transform::components::Transform;

use crate::controller::Controlled;
use crate::floor::TriggerNextFloorMessage;
use crate::map::generation::MapResource;
use crate::player::Player;
use crate::state::State;

pub fn restrict_movement(
    mut controlled_query: Query<(&Controlled, &mut Transform, Option<&State>)>,
    map_resource: Res<MapResource>,
) {
    let Ok((controlled, mut transform, state)) = controlled_query.single_mut() else {
        return;
    };

    if let Some(move_to) = controlled.move_to {
        if state.map_or_else(|| true, |s| s.equals(State::Walking)) {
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

pub fn travel_through_portal(
    player_query: Query<&Transform, With<Player>>,
    map_resource: Res<MapResource>,
    mut timer: Local<f32>,
    delta: Res<Time>,
    mut level_writer: MessageWriter<TriggerNextFloorMessage>,
) {
    for transform in player_query.iter() {
        if map_resource
            .get_aprox_tile(&transform.translation.xy())
            .map(|tile| tile.last_room && tile.is_center)
            .unwrap_or(false)
        {
            *timer += delta.delta_secs();

            if *timer > 3. {
                *timer = 0.0;
                level_writer.write(TriggerNextFloorMessage);
            }
        } else {
            *timer = 0.0;
        }
    }
}

use bevy::ecs::message::MessageWriter;
use bevy::math::{Vec2, Vec3Swizzles};
use bevy::prelude::{Has, Query, Res, ResMut, Resource, Time, With};
use bevy::transform::components::Transform;

use crate::floor::FloorResource;
use crate::manifest::floor::{DomainManifest, EnemyPalette};
use crate::map::generation::MapResource;
use crate::player::Player;
use crate::rendering::cinematic::BeginDescent;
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
                    .get_tile_at_world_pos(&end)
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

// The outer masonry is decorative. Only the opening charges the exit.
pub(crate) const PORTAL_RADIUS: f32 = super::generation::TILE_SIZE * 1.2;
pub(crate) const PORTAL_HOLD_SECONDS: f32 = 1.5;
const UNSEAL_SECONDS: f32 = 0.65;

#[derive(Default, Resource)]
pub(crate) struct PortalProgress {
    pub destination: Option<Vec2>,
    elapsed: f32,
    opening: f32,
    pub boss_locked: bool,
    pub theme: EnemyPalette,
    pub changes_biome: bool,
}

impl PortalProgress {
    pub fn new(destination: Option<Vec2>) -> Self {
        Self {
            destination,
            elapsed: 0.0,
            opening: 0.0,
            ..Default::default()
        }
    }

    pub fn set_theme(&mut self, domains: &DomainManifest, depth: u32) {
        let current = domains
            .spawn_mix(depth)
            .map(|mix| mix.current.palette)
            .unwrap_or_default();
        self.theme = domains
            .spawn_mix(depth + 1)
            .map_or(current, |mix| mix.current.palette);
        self.changes_biome = self.destination.is_some() && self.theme != current;
    }

    #[cfg(test)]
    pub fn open(&mut self) {
        self.opening = 1.0;
    }

    pub fn opening(&self) -> f32 {
        self.opening
    }

    pub fn is_open(&self) -> bool {
        self.destination.is_some() && !self.boss_locked && self.opening >= 1.0
    }

    pub fn fraction(&self) -> f32 {
        self.elapsed / PORTAL_HOLD_SECONDS
    }
}

pub(crate) fn travel_through_portal(
    player_query: Query<(&Transform, &Health), With<Player>>,
    floor: Res<FloorResource>,
    mut portal: ResMut<PortalProgress>,
    delta: Res<Time>,
    mut level_writer: MessageWriter<BeginDescent>,
) {
    // Use this floor's roster after kills are removed. A late kill message
    // from a previous floor cannot open this one, and empty rooms work too.
    if portal.destination.is_none() || portal.boss_locked || !floor.enemies.is_empty() {
        portal.opening = 0.0;
        portal.elapsed = 0.0;
        return;
    }
    if !portal.is_open() {
        portal.opening = (portal.opening + delta.delta_secs() / UNSEAL_SECONDS).min(1.0);
        return;
    }
    let (Some(destination), Ok((transform, health))) = (portal.destination, player_query.single())
    else {
        portal.elapsed = 0.0;
        return;
    };
    // A power is still waiting beside it. Nobody should fall past one.
    if health.current == 0
        || floor.pending_relics > 0
        || transform.translation.xy().distance_squared(destination) > (PORTAL_RADIUS * 0.62).powi(2)
    {
        portal.elapsed = 0.0;
        return;
    }

    if portal.elapsed < PORTAL_HOLD_SECONDS {
        portal.elapsed = (portal.elapsed + delta.delta_secs()).min(PORTAL_HOLD_SECONDS);
        if portal.elapsed >= PORTAL_HOLD_SECONDS {
            level_writer.write(BeginDescent);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::prelude::*;

    use super::*;

    #[test]
    fn portal_previews_the_resident_palette_of_the_next_floor() {
        use EnemyPalette::*;
        let domains = crate::manifest::floor::shipped_manifest();
        let mut portal = PortalProgress::new(Some(Vec2::ZERO));
        for (depth, theme, changes) in [
            (4, Keep, false),
            (5, Choir, true),
            (9, Choir, false),
            (10, Kiln, true),
            (14, Kiln, false),
            (15, Crown, true),
            (19, Crown, false),
            (20, Cathedral, true),
            (24, Cathedral, false),
            (25, Crypt, true),
            (29, Crypt, false),
            (30, Garden, true),
            (34, Garden, false),
        ] {
            portal.set_theme(&domains, depth);
            assert_eq!((portal.theme, portal.changes_biome), (theme, changes));
        }
    }

    #[test]
    fn exit_progress_resets_when_leaving_and_submits_once_when_full() {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs(1));
        app.insert_resource(time)
            .init_resource::<FloorResource>()
            .insert_resource(PortalProgress::new(Some(Vec2::ZERO)))
            .add_message::<BeginDescent>()
            .add_systems(Update, travel_through_portal);
        let player = app
            .world_mut()
            .spawn((Player, Transform::default(), Health::new(100)))
            .id();

        app.world_mut().resource_mut::<PortalProgress>().boss_locked = true;
        for _ in 0..4 {
            app.update();
        }
        let requests = app.world().resource::<Messages<BeginDescent>>();
        assert_eq!(requests.get_cursor().read(requests).count(), 0);
        assert_eq!(app.world().resource::<PortalProgress>().fraction(), 0.0);
        app.world_mut().resource_mut::<PortalProgress>().boss_locked = false;
        app.update();
        assert!(app.world().resource::<PortalProgress>().is_open());
        assert_eq!(app.world().resource::<PortalProgress>().fraction(), 0.0);

        app.update();
        assert_eq!(
            app.world().resource::<PortalProgress>().fraction(),
            1.0 / PORTAL_HOLD_SECONDS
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
            .x = 7.0;
        for _ in 0..3 {
            app.update();
        }
        let requests = app.world().resource::<Messages<BeginDescent>>();
        assert_eq!(requests.get_cursor().read(requests).count(), 1);
        assert_eq!(app.world().resource::<PortalProgress>().fraction(), 1.0);
    }
}

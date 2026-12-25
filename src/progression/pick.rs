//! Taking a power. When the last enemy of a floor is dead and the portal opens, three
//! powers float out of it. He takes one by walking into it, and then the way down is free.
use bevy::prelude::*;
use turborand::{rng::Rng, TurboRand};

use super::RELICS;
use crate::{
    floor::FloorResource,
    map::{generation::MapResource, walkable::PortalProgress},
    player::{
        combat::{PlayerCombat, RunUpgrade},
        Player,
    },
};

/// Close enough to take one.
const REACH: f32 = 9.;
/// The portal opens, or the last three leave, before new ones come.
const WAIT: f32 = 0.4;
/// They need this long to fly out.
const READY: f32 = 0.5;
/// Left, below and right of the portal as seen on the screen, and how far from its middle.
/// The one below is further, or it would float over the hole.
const SIDES: [(f32, f32); 3] = [(180., 21.), (270., 31.), (0., 21.)];
/// Closer where the floor ends early.
const CLOSER: [f32; 4] = [1., 0.87, 0.75, 0.62];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Piece {
    pub power: RunUpgrade,
    pub at: Vec2,
    /// Seconds since it left the portal. Below zero it is still inside.
    pub age: f32,
    /// He was away from it at least once, so he can not take one by accident.
    free: bool,
}

impl Piece {
    pub fn new(power: RunUpgrade, at: Vec2) -> Self {
        Self {
            power,
            at,
            age: -WAIT,
            free: false,
        }
    }
}

pub(super) fn offer_powers(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    portal: Res<PortalProgress>,
    map: Res<MapResource>,
    mut players: Query<(&Transform, &mut PlayerCombat), With<Player>>,
    mut floor: ResMut<FloorResource>,
) {
    let door = portal.destination.filter(|_| portal.is_open());
    let (Some(door), Ok((body, mut build))) = (door, players.single_mut()) else {
        if !floor.relic_offer.is_empty() {
            floor.relic_offer.clear();
        }
        return;
    };
    if floor.pending_relics == 0 {
        return;
    }
    if floor.relic_offer.is_empty() {
        let spots = spots(&map, door);
        floor.relic_offer = roll(&build)
            .into_iter()
            .zip(spots)
            .map(|(power, at)| Piece::new(power, at))
            .collect();
        if floor.relic_offer.is_empty() {
            // He has them all.
            floor.pending_relics = 0;
        }
        return;
    }
    let hero = body.translation.xy();
    let mut taken = None;
    for piece in &mut floor.relic_offer {
        piece.age += time.delta_secs();
        let near = hero.distance(piece.at) < REACH;
        piece.free |= !near;
        if near && piece.free && piece.age > READY && taken.is_none() {
            taken = Some(piece.power);
        }
    }
    // The number keys still work, left to right.
    let by_key = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3]
        .iter()
        .position(|&key| keys.just_pressed(key))
        .and_then(|slot| floor.relic_offer.get(slot))
        .map(|piece| piece.power);
    if let Some(power) = taken.or(by_key) {
        build.grant(power);
        floor.pending_relics -= 1;
        floor.relic_offer.clear();
    }
}

fn roll(build: &PlayerCombat) -> Vec<RunUpgrade> {
    let mut left: Vec<_> = RELICS
        .into_iter()
        .filter(|&power| !build.has(power))
        .filter(|power| power.needs().iter().all(|&first| build.has(first)))
        .collect();
    Rng::new().shuffle(&mut left);
    left.truncate(SIDES.len());
    left
}

/// The camera looks at the floor turned by an eighth: right on the screen is (1, 1).
fn on_floor(angle: f32) -> Vec2 {
    Vec2::from_angle((angle + 45.).to_radians())
}

/// Three places around the portal where he can stand.
fn spots(map: &MapResource, door: Vec2) -> [Vec2; 3] {
    let stands = |at: Vec2| {
        [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
            .iter()
            .all(|&step| {
                map.get_tile_at_world_pos(&(at + step * 3.5))
                    .is_some_and(|tile| tile.walkable)
            })
            && map.clip_player_move(at, at) == at
    };
    SIDES.map(|(side, away)| {
        let turns = [0., 15., -15., 30., -30., 45., -45.];
        CLOSER
            .iter()
            .flat_map(|&part| turns.map(|turn| door + on_floor(side + turn) * away * part))
            .find(|&at| stands(at))
            // The portal itself always has floor around it.
            .unwrap_or(door + on_floor(side) * away * CLOSER[3])
    })
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::map::map::{generate_map, Map, Room};

    fn arena() -> MapResource {
        MapResource::new(Map {
            rooms: vec![Room::new(IVec2::new(8, 8), 5)],
            bridges: Vec::new(),
        })
    }

    fn scene(pending: u8) -> (App, Entity, Vec2) {
        let map = arena();
        let door = map.exit_position().unwrap();
        let mut portal = PortalProgress::new(Some(door));
        portal.open();
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Time>()
            .insert_resource(map)
            .insert_resource(portal)
            .insert_resource(FloorResource {
                pending_relics: pending,
                ..default()
            })
            .add_systems(Update, offer_powers);
        let hero = app
            .world_mut()
            .spawn((
                Player,
                PlayerCombat::default(),
                Transform::from_translation(door.extend(0.)),
            ))
            .id();
        app.update();
        (app, hero, door)
    }

    fn step(app: &mut App) -> Vec<Piece> {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs(1));
        app.update();
        app.world().resource::<FloorResource>().relic_offer.clone()
    }

    #[test]
    fn he_walks_into_one_and_gets_only_that_one() {
        let (mut app, hero, _) = scene(2);
        let pieces = step(&mut app);
        assert_eq!(pieces.len(), 3);
        let walk = |app: &mut App, to: Vec2| {
            app.world_mut()
                .get_mut::<Transform>(hero)
                .unwrap()
                .translation = to.extend(0.);
        };
        walk(&mut app, pieces[1].at);
        assert!(step(&mut app).is_empty());
        let build = app.world().get::<PlayerCombat>(hero).unwrap();
        assert_eq!(build.upgrades(), [pieces[1].power]);
        assert_eq!(app.world().resource::<FloorResource>().pending_relics, 1);

        // The next three come out where he stands. He has to step away first.
        let next = step(&mut app);
        assert_eq!(next.len(), 3);
        assert!(next.iter().all(|piece| piece.power != pieces[1].power));
        assert_eq!(step(&mut app).len(), 3);
        walk(&mut app, Vec2::ZERO);
        step(&mut app);
        walk(&mut app, pieces[1].at);
        assert!(step(&mut app).is_empty());
        assert!(step(&mut app).is_empty());
    }

    #[test]
    fn nothing_is_left_waiting_when_he_owns_them_all() {
        let (mut app, hero, _) = scene(0);
        let mut build = app.world_mut().get_mut::<PlayerCombat>(hero).unwrap();
        build.grant(RunUpgrade::FlipFinisher);
        build.grant(RunUpgrade::SmokeForm);
        RELICS.into_iter().for_each(|power| build.grant(power));
        app.world_mut()
            .resource_mut::<FloorResource>()
            .pending_relics = 1;
        assert!(step(&mut app).is_empty());
        assert_eq!(app.world().resource::<FloorResource>().pending_relics, 0);
    }

    #[test]
    fn every_floor_has_room_for_three() {
        let domains = crate::manifest::floor::shipped_manifest();
        let check = |map: &MapResource| {
            let door = map.exit_position().unwrap();
            let spots = spots(map, door);
            for (n, at) in spots.iter().enumerate() {
                assert!(map.get_tile_at_world_pos(at).unwrap().walkable);
                assert!(at.distance(door) > 12.);
                assert!(spots[..n]
                    .iter()
                    .all(|other| other.distance(*at) > 2. * REACH));
            }
            // On the screen: left, below, right.
            let across = spots.map(|at| at.x + at.y - door.x - door.y);
            assert!(across[0] < across[1] && across[1] < across[2]);
        };
        check(&arena());
        for depth in 1..35 {
            let domain = domains
                .domains
                .values()
                .find(|domain| (domain.floors.0..=domain.floors.1).contains(&depth))
                .unwrap();
            for seed in 0..20 {
                let plan = domains.floor_plan(domain, depth);
                check(&MapResource::new(generate_map(&plan, seed)));
            }
        }
    }
}

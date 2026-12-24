use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::{IVec2, Vec2},
};
use turborand::{rng::Rng, SeededCore, TurboRand};

use crate::{
    manifest::floor::FloorPlan, map::generation::TILE_SIZE, movement::direction::Direction,
};

#[derive(Clone, Debug, PartialEq)]
pub struct Room {
    pub pos: IVec2,
    pub radius: i32,
}

impl Room {
    pub fn new(pos: IVec2, radius: i32) -> Self {
        Room { pos, radius }
    }
}

#[derive(Clone, Debug)]
pub struct Bridge {
    pub pos: Vec<IVec2>,
}

impl Bridge {
    pub fn new(pos: Vec<IVec2>) -> Self {
        Bridge { pos }
    }
}

#[derive(Clone, Debug)]
pub enum TileVariant {
    Standard,
    Approach,
    Bridge,
}

#[derive(Clone, Debug)]
pub struct Tile {
    pub pos: IVec2,
    pub walkable: bool,
    pub is_center: bool,
    pub empty_neighbors: Vec<Direction>,
    pub variant: TileVariant,
    pub spawnable: bool,
    pub firt_room: bool,
    pub last_room: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Map {
    pub rooms: Vec<Room>,
    pub bridges: Vec<Bridge>,
}

impl Map {
    pub(crate) fn generate_tiles(&self) -> HashMap<IVec2, Tile> {
        let mut tiles = HashMap::<IVec2, Tile>::new();

        for (i, room) in self.rooms.iter().enumerate() {
            for x in -room.radius..=room.radius {
                for y in -room.radius..=room.radius {
                    //Remove corners
                    if x.abs() == room.radius && y.abs() == room.radius {
                        continue;
                    }

                    let pos = room.pos + IVec2::new(x, y);
                    let world_pos = pos * TILE_SIZE as i32;
                    //let walkable = x * x + y * y <= room.radius * room.radius;
                    let is_center = x == 0 && y == 0;

                    tiles.insert(
                        world_pos,
                        Tile {
                            pos,
                            walkable: true,
                            is_center,
                            empty_neighbors: Vec::new(),
                            variant: TileVariant::Standard,
                            spawnable: true,
                            firt_room: i == 0,
                            last_room: i == self.rooms.len() - 1,
                        },
                    );
                }
            }
        }

        // Keep the approaches free of pillars, debris and spawns without
        // widening a non-spawnable strip through the entire room.
        for pair in self.rooms.windows(2) {
            let dir = (pair[1].pos - pair[0].pos).signum();
            for (room, step) in [(&pair[0], dir), (&pair[1], -dir)] {
                for distance in 1..=room.radius {
                    let pos = (room.pos + step * distance) * TILE_SIZE as i32;
                    if let Some(tile) = tiles.get_mut(&pos) {
                        tile.variant = TileVariant::Approach;
                        tile.spawnable = false;
                    }
                }
            }
        }
        for &pos in self.bridges.iter().flat_map(|bridge| &bridge.pos) {
            tiles.entry(pos * TILE_SIZE as i32).or_insert_with(|| Tile {
                pos,
                walkable: true,
                is_center: false,
                empty_neighbors: Vec::new(),
                variant: TileVariant::Bridge,
                spawnable: false,
                firt_room: false,
                last_room: false,
            });
        }

        let existing_positions: HashSet<IVec2> = tiles.keys().cloned().collect();

        for (pos, tile) in tiles.iter_mut() {
            tile.empty_neighbors = Direction::values()
                .iter()
                .filter(|direction| {
                    let neighbor_pos = *pos + direction.vec().as_ivec2() * TILE_SIZE as i32;
                    !existing_positions.contains(&neighbor_pos)
                })
                .cloned() // Copy the Direction enum into the vector
                .collect();

            if !tile.empty_neighbors.is_empty() || tile.is_center {
                tile.spawnable = false;
            }
        }

        tiles
    }
}

pub fn generate_map(plan: &FloorPlan, seed: u64) -> Map {
    let rng = Rng::with_seed(seed);
    let p = plan.profile;
    let count = plan.rooms.floor() as usize + usize::from(rng.f32() < plan.rooms.fract());
    let radius = || rng.i32(p.room_radius.0..=p.room_radius.1);
    let directions = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y];
    let mut forward = directions[rng.usize(..4)];
    let mut rooms = vec![Room::new(IVec2::new(8, 8), radius())];
    let mut bridges = Vec::new();
    for index in 1..count {
        let previous = &rooms[index - 1];
        let next_radius = radius();
        let length = rng.i32(p.bridge_length.0..=p.bridge_length.1);
        let width = if rng.u8(0..100) < p.narrow_percent {
            1
        } else {
            rng.i32(p.bridge_width.0..=p.bridge_width.1)
        };
        let side = IVec2::new(-forward.y, forward.x) * if rng.bool() { 1 } else { -1 };
        let choices = if index > 1 && rng.u8(0..100) < p.turn_percent {
            [side, -side, forward]
        } else {
            [forward, side, -side]
        };
        let separation = previous.radius + next_radius + length + 1;
        let candidate = choices.into_iter().find_map(|dir| {
            let next = Room::new(previous.pos + dir * separation, next_radius);
            let bridge = generate_bridge(previous, dir, length, width);
            clear_of_layout(&rooms[..index - 1], &bridges, &next, &bridge)
                .then_some((dir, next, bridge))
        });
        let Some((dir, next, bridge)) = candidate else {
            // A spiral can box in its exit. A straight layout always fits.
            let mut straight = *plan;
            straight.profile.turn_percent = 0;
            return generate_map(&straight, seed);
        };
        forward = dir;
        bridges.push(bridge);
        rooms.push(next);
    }
    Map { rooms, bridges }
}

fn clear_of_layout(rooms: &[Room], bridges: &[Bridge], next: &Room, bridge: &Bridge) -> bool {
    // Leave at least one empty tile between unrelated pieces, including corners.
    let near = |a: IVec2, b: IVec2, radius: i32| (a - b).abs().max_element() <= radius + 1;
    !rooms.iter().any(|room| {
        near(room.pos, next.pos, room.radius + next.radius)
            || bridge
                .pos
                .iter()
                .any(|&pos| near(room.pos, pos, room.radius))
    }) && !bridges.iter().flat_map(|b| &b.pos).any(|&pos| {
        near(pos, next.pos, next.radius) || bridge.pos.iter().any(|&other| near(pos, other, 0))
    })
}

fn generate_bridge(from: &Room, dir: IVec2, length: i32, width: i32) -> Bridge {
    let side = IVec2::new(-dir.y, dir.x);
    let mut tiles = Vec::new();
    for step in 1..=length {
        let center = from.pos + dir * (from.radius + step);
        for lane in 0..width {
            tiles.push(center + side * (lane - width / 2));
        }
    }
    Bridge::new(tiles)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::floor::shipped_manifest;

    #[test]
    fn seeded_layouts_preserve_a_walkable_route_and_portal() {
        let manifest = shipped_manifest();
        for domain in manifest.domains.values() {
            for depth in domain.floors.0..domain.floors.1 {
                let plan = manifest.floor_plan(domain, depth);
                for seed in 0..64 {
                    let map = generate_map(&plan, seed);
                    assert!((map.rooms.len() as f32 - plan.rooms).abs() < 1.0);
                    check_layout(&map, &plan, seed);
                }
            }
        }
    }

    fn check_layout(map: &Map, plan: &FloorPlan, seed: u64) {
        let tile_size = TILE_SIZE as i32;
        let p = plan.profile;
        let mut expected = 0;
        for room in &map.rooms {
            assert!((p.room_radius.0..=p.room_radius.1).contains(&room.radius));
            expected += ((room.radius * 2 + 1).pow(2) - 4) as usize;
        }
        assert_eq!(map.bridges.len() + 1, map.rooms.len());
        for (pair, bridge) in map.rooms.windows(2).zip(&map.bridges) {
            let delta = pair[1].pos - pair[0].pos;
            let length = delta.abs().max_element() - pair[0].radius - pair[1].radius - 1;
            assert!((p.bridge_length.0..=p.bridge_length.1).contains(&length));
            let width = bridge.pos.len() as i32 / length;
            assert!(
                (p.bridge_width.0..=p.bridge_width.1).contains(&width)
                    || (p.narrow_percent > 0 && width == 1)
            );
            for step in 1..=length {
                let row = bridge.pos.iter().filter(|&&pos| {
                    (pos - pair[0].pos).dot(delta.signum()) == pair[0].radius + step
                });
                assert_eq!(row.count(), width as usize);
            }
            expected += bridge.pos.len();
        }
        let tiles = map.generate_tiles();
        assert_eq!(tiles.len(), expected, "overlap for seed {seed}");
        let bridge_tiles = tiles.values().filter(|t| matches!(t.variant, TileVariant::Bridge));
        assert_eq!(bridge_tiles.count(), map.bridges.iter().map(|b| b.pos.len()).sum::<usize>());
        for pos in map.bridges.iter().flat_map(|b| &b.pos) {
            let tile = &tiles[&(*pos * tile_size)];
            assert!(matches!(tile.variant, TileVariant::Bridge));
            assert!(!tile.spawnable);
        }
        let start = map.rooms.first().unwrap().pos * tile_size;
        let exit = map.rooms.last().unwrap().pos * tile_size;
        assert!(tiles[&start].is_center && tiles[&start].firt_room);
        assert!(tiles[&exit].is_center && tiles[&exit].last_room);

        let mut visited = HashSet::from([start]);
        let mut frontier = vec![start];
        while let Some(tile) = frontier.pop() {
            for step in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
                let neighbor = tile + step * tile_size;
                if tiles.get(&neighbor).is_some_and(|tile| tile.walkable)
                    && visited.insert(neighbor)
                {
                    frontier.push(neighbor);
                }
            }
        }
        assert_eq!(
            visited.len(),
            tiles.len(),
            "disconnected floor for seed {seed}"
        );
    }

    #[test]
    fn turn_and_chokepoint_settings_control_the_route() {
        let manifest = shipped_manifest();
        let domain = manifest.domains.values().find(|d| d.floors.0 == 1).unwrap();
        let mut plan = manifest.floor_plan(domain, 4);
        plan.profile.turn_percent = 100;
        plan.profile.narrow_percent = 100;
        let map = generate_map(&plan, 42);
        let rooms = &map.rooms;
        assert_eq!(
            (rooms[1].pos - rooms[0].pos).dot(rooms[2].pos - rooms[1].pos),
            0
        );
        assert!(map.bridges.iter().all(|b| b.pos.len() <= 5));
    }

    #[test]
    fn seed_reproduces_rooms_and_bridges() {
        let manifest = shipped_manifest();
        let domain = manifest.domains.values().find(|d| d.floors.0 == 1).unwrap();
        let domain = manifest.floor_plan(domain, 4);
        let first = generate_map(&domain, 42);
        let same = generate_map(&domain, 42);
        let different = generate_map(&domain, 43);
        assert_eq!(first.rooms, same.rooms);
        assert!(first
            .bridges
            .iter()
            .zip(&same.bridges)
            .all(|(left, right)| left.pos == right.pos));
        assert_ne!(first.rooms, different.rooms);
    }
}

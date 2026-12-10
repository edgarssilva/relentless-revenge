use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::{IVec2, Vec2},
};
use turborand::{rng::Rng, SeededCore, TurboRand};

use crate::{
    manifest::floor::DomainData, map::generation::TILE_SIZE, movement::direction::Direction,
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
    Accented,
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

        for bridge in &self.bridges {
            for pos in &bridge.pos {
                tiles.entry(*pos * TILE_SIZE as i32).and_modify(|tile| {
                    if !tile.is_center {
                        tile.variant = TileVariant::Accented;
                    }
                    tile.spawnable = false;
                }).or_insert_with(||
                    Tile {
                        pos: *pos,
                        walkable: true,
                        is_center: false,
                        empty_neighbors: Vec::new(),
                        variant: TileVariant::Accented,
                        spawnable: false, //TODO: Should be fine to make the bridges spawnable
                        firt_room: false,
                        last_room: false,
                    }
                );
            }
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

pub fn generate_map(domain: &DomainData, seed: u64) -> Map {
    let rand = Rng::with_seed(seed);
    let room_count = rand.u32(domain.rooms.0..=domain.rooms.1).max(1);
    let radius = || rand.u32(domain.room_size.0..=domain.room_size.1).max(1) as i32;
    let mut rooms = vec![Room::new(IVec2::new(8, 8), radius())];
    let mut bridges = Vec::new();

    let directions = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y];
    let forward = directions[rand.usize(..directions.len())];
    let lateral = IVec2::new(-forward.y, forward.x);
    for _ in 1..room_count {
        let previous = rooms.last().unwrap();
        let next_radius = radius();
        let gap = rand.i32(2..=4);
        let separation = previous.radius + next_radius + gap;
        let sideways = rand.i32(-next_radius..=next_radius);
        let next = previous.pos + forward * separation + lateral * sideways;

        bridges.push(generate_bridge(previous.pos, next, forward, lateral, sideways, &rand));
        rooms.push(Room::new(next, next_radius));
    }

    Map { rooms, bridges }
}

fn generate_bridge(
    from: IVec2,
    to: IVec2,
    forward: IVec2,
    lateral: IVec2,
    sideways: i32,
    rand: &Rng,
) -> Bridge {
    let mut path = Vec::new();
    let mut current = from;
    let lateral_step = lateral * sideways.signum();
    while current != to {
        let remaining = to - current;
        let can_step_forward = remaining.dot(forward) > 0;
        let can_step_sideways = remaining.dot(lateral_step) > 0;
        current += if can_step_sideways && (!can_step_forward || rand.bool()) {
            lateral_step
        } else {
            forward
        };
        path.push(current);
    }
    Bridge::new(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entrance() -> DomainData {
        DomainData {
            name: "Entrance".into(),
            floors: (1, 5),
            rooms: (2, 3),
            room_size: (3, 4),
            boss: String::new(),
            enemies_count: (0, 0),
            enemies: Vec::new(),
        }
    }

    #[test]
    fn seeded_layouts_preserve_a_walkable_route_and_portal() {
        let domain = entrance();
        let tile_size = TILE_SIZE as i32;
        for seed in 0..32 {
            let map = generate_map(&domain, seed);
            let tiles = map.generate_tiles();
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
            assert_eq!(visited.len(), tiles.len(), "disconnected floor for seed {seed}");
        }
    }

    #[test]
    fn seed_reproduces_rooms_and_bridges() {
        let domain = entrance();
        let first = generate_map(&domain, 42);
        let same = generate_map(&domain, 42);
        let different = generate_map(&domain, 43);
        assert_eq!(first.rooms, same.rooms);
        assert!(first.bridges.iter().zip(&same.bridges).all(|(left, right)| left.pos == right.pos));
        assert_ne!(first.rooms, different.rooms);
    }
}

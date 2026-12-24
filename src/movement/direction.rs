use bevy::prelude::{Component, Vec2};

#[derive(Component, PartialEq, Eq, Hash, Clone, Copy, Debug)]
pub enum Direction {
    North,
    South,
    West,
    East,
}

impl Direction {
    pub fn vec(&self) -> Vec2 {
        match *self {
            Self::North => Vec2::Y,
            Self::South => -Vec2::Y,
            Self::West => -Vec2::X,
            Self::East => Vec2::X,
        }
    }

    pub fn values() -> [Self; 4] {
        [Self::North, Self::South, Self::West, Self::East]
    }

    pub fn set(&mut self, direction: Direction) {
        *self = direction;
    }
}

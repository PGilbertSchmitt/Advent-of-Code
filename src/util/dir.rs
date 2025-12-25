use crate::util::pair::Pair;

pub enum Dir {
    Up,
    Down,
    Right,
    Left,
}

impl Dir {
    pub fn turn_right(&self) -> Self {
        match self {
            Self::Up => Self::Right,
            Self::Down => Self::Left,
            Self::Right => Self::Down,
            Self::Left => Self::Up,
        }
    }

    pub fn turn_left(&self) -> Self {
        match self {
            Self::Up => Self::Left,
            Self::Down => Self::Right,
            Self::Right => Self::Up,
            Self::Left => Self::Down,
        }
    }

    pub fn move_pair(&self, pair: &mut Pair, distance: i64) {
        match self {
            Self::Right => pair.0 += distance,
            Self::Left => pair.0 -= distance,
            Self::Down => pair.1 += distance,
            Self::Up => pair.1 -= distance,
        }
    }
}

use std::ops::Add;

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub struct Pair(pub i64, pub i64);

impl Add<Pair> for Pair {
    type Output = Self;
    fn add(self, rhs: Pair) -> Self::Output {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}

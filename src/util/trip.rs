
#[derive(Debug)]
pub struct Trip(pub i64, pub i64, pub i64);

impl Trip {
    pub fn origin() -> Self {
        Self(0, 0, 0)
    }
}
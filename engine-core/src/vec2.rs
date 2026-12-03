#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Vec2 {
    x: f64,
    y: f64,
}

impl Vec2 {
    pub(crate) const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub(crate) const fn x(&self) -> f64 {
        self.x
    }

    pub(crate) const fn y(&self) -> f64 {
        self.y
    }
}

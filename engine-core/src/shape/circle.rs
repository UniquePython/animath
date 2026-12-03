#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Circle {
    radius: f64,
}

impl Circle {
    pub(crate) const fn new(radius: f64) -> Self {
        Self { radius }
    }

    pub(crate) const fn radius(&self) -> f64 {
        self.radius
    }
}

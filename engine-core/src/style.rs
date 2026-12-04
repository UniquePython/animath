use crate::color::Color;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Style {
    fill: Color,
}

impl Style {
    pub fn new(fill: impl Into<Color>) -> Self {
        Self { fill: fill.into() }
    }

    pub const fn fill(self) -> Color {
        self.fill
    }
}

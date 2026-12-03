use crate::color::Color;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Style {
    fill: Color,
}

impl Style {
    pub const fn new(fill: Color) -> Self {
        Self { fill }
    }

    pub const fn fill(self) -> Color {
        self.fill
    }
}

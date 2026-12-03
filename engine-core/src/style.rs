use crate::color::Color;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Style {
    fill: Color,
}

impl Style {
    pub(crate) const fn new(fill: Color) -> Self {
        Self { fill }
    }

    pub const fn fill(self) -> Color {
        self.fill
    }
}

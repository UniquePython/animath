use crate::shape::Shape;
use crate::style::Style;
use crate::transform::Transform;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedObject {
    shape: Shape,
    transform: Transform,
    style: Style,
}

impl ResolvedObject {
    pub(crate) const fn new(shape: Shape, transform: Transform, style: Style) -> Self {
        Self {
            shape,
            transform,
            style,
        }
    }

    pub const fn shape(self) -> Shape {
        self.shape
    }

    pub const fn transform(self) -> Transform {
        self.transform
    }

    pub const fn style(self) -> Style {
        self.style
    }
}

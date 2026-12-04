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
    pub(crate) fn new(shape: impl Into<Shape>, transform: Transform, style: Style) -> Self {
        Self {
            shape: shape.into(),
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

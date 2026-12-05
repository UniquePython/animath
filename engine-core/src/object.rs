use crate::shape::Shape;
use crate::style::Style;
use crate::transform::Transform;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Object {
    shape: Shape,
    transform: Transform,
    style: Style,
}

impl Object {
    pub fn new(shape: impl Into<Shape>) -> Self {
        Self {
            shape: shape.into(),
            transform: Transform::default(),
            style: Style::default(),
        }
    }

    pub(crate) const fn shape(&self) -> Shape {
        self.shape
    }

    pub(crate) const fn transform(&self) -> Transform {
        self.transform
    }

    pub(crate) const fn style(&self) -> Style {
        self.style
    }

    pub fn with_transform(mut self, transform: Transform) -> Self {
        self.transform = transform;
        self
    }

    pub fn with_style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }
}

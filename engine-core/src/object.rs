use crate::shape::Shape;
use crate::transform::Transform;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Object {
    shape: Shape,
    transform: Transform,
}

impl Object {
    pub(crate) const fn new(shape: Shape, transform: Transform) -> Self {
        Self { shape, transform }
    }

    pub(crate) const fn shape(&self) -> Shape {
        self.shape
    }

    pub(crate) const fn transform(&self) -> Transform {
        self.transform
    }
}

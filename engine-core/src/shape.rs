mod circle;

pub(crate) use circle::Circle;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Shape {
    Circle(Circle),
}

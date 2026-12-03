mod circle;
mod rectangle;

pub(crate) use circle::Circle;
pub(crate) use rectangle::Rectangle;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Shape {
    Circle(Circle),
    Rectangle(Rectangle),
}

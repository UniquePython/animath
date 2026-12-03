mod circle;
mod rectangle;

pub use circle::Circle;
pub use rectangle::Rectangle;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Circle(Circle),
    Rectangle(Rectangle),
}

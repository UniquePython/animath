mod circle;

pub(crate) use circle::Circle;

pub(crate) enum Shape {
    Circle(Circle),
}

use engine_core::{ResolvedObject, shape::Shape};
use renderer_api::FrameBuffer;

mod circle;
mod rectangle;

pub(crate) fn rasterize(frame: &mut FrameBuffer, object: &ResolvedObject) {
    match object.shape() {
        Shape::Circle(circle) => {
            circle::rasterize(frame, circle, object.transform(), object.style())
        }
        Shape::Rectangle(rect) => {
            rectangle::rasterize(frame, rect, object.transform(), object.style())
        }
    }
}

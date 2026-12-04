use engine_core::{Camera, ResolvedObject, shape::Shape};
use renderer_api::FrameBuffer;

mod circle;
mod rectangle;

pub(crate) fn rasterize(frame: &mut FrameBuffer, object: &ResolvedObject, camera: Camera) {
    match object.shape() {
        Shape::Circle(circle) => {
            circle::rasterize(frame, camera, circle, object.transform(), object.style())
        }
        Shape::Rectangle(rectangle) => {
            rectangle::rasterize(frame, camera, rectangle, object.transform(), object.style())
        }
    }
}

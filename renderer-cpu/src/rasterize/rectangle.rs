use engine_core::{Camera, Style, Transform, Vec2, shape::Rectangle};
use renderer_api::{FrameBuffer, world_length_to_pixel, world_to_pixel};

pub(super) fn rasterize(
    frame: &mut FrameBuffer,
    camera: Camera,
    rectangle: Rectangle,
    transform: Transform,
    style: Style,
) {
    let center = world_to_pixel(transform.position(), camera, frame.width(), frame.height());
    let half_extent = world_length_to_pixel(
        Vec2::new(rectangle.width(), rectangle.height()) * transform.scale() * 0.5,
        camera,
    );

    let total_rotation = camera.tilt() - transform.rotation();
    let (sin, cos) = total_rotation.to_rad().sin_cos();

    let bbox_half_extent = Vec2::new(
        (half_extent.x() * cos).abs() + (half_extent.y() * sin).abs(),
        (half_extent.x() * sin).abs() + (half_extent.y() * cos).abs(),
    );

    let bounds = Vec2::new(frame.width() as f64, frame.height() as f64);
    let min = (center - bbox_half_extent).floor().max(Vec2::ZERO);
    let max = (center + bbox_half_extent).ceil().min(bounds);

    let minx = min.x() as usize;
    let maxx = max.x() as usize;
    let miny = min.y() as usize;
    let maxy = max.y() as usize;

    for y in miny..maxy {
        for x in minx..maxx {
            let delta = Vec2::new(x as f64, y as f64) - center + 0.5_f64;
            let local_delta = delta.rotate_by(sin, cos);
            if local_delta.x().abs() <= half_extent.x() && local_delta.y().abs() <= half_extent.y()
            {
                frame[(x, y)] = style.fill();
            }
        }
    }
}

use engine_core::{Camera, Style, Transform, Vec2, shape::Circle};
use renderer_api::{FrameBuffer, world_length_to_pixel, world_to_pixel};

pub(super) fn rasterize(
    frame: &mut FrameBuffer,
    camera: Camera,
    circle: Circle,
    transform: Transform,
    style: Style,
) {
    let center = world_to_pixel(transform.position(), camera, frame.width(), frame.height());
    let radii = world_length_to_pixel(Vec2::splat(circle.radius()) * transform.scale(), camera);

    let bounds = Vec2::new(frame.width() as f64, frame.height() as f64);

    let min = (center - radii).floor().max(Vec2::ZERO);
    let max = (center + radii).ceil().min(bounds);

    let minx = min.x() as usize;
    let maxx = max.x() as usize;
    let miny = min.y() as usize;
    let maxy = max.y() as usize;

    for y in miny..maxy {
        for x in minx..maxx {
            let delta = Vec2::new(x as f64, y as f64) - center + 0.5;
            let normalized = (delta / radii).length2();
            if normalized <= 1.0 {
                frame[(x, y)] = style.fill();
            }
        }
    }
}

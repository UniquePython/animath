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
    let inv_radii = radii.reciprocal();

    let total_rotation = camera.tilt() - transform.rotation();
    let (sin, cos) = total_rotation.to_rad().sin_cos();

    let half_extent = Vec2::new(
        (radii.x() * cos).hypot(radii.y() * sin),
        (radii.x() * sin).hypot(radii.y() * cos),
    );

    let bounds = Vec2::new(frame.width() as f64, frame.height() as f64);
    let min = (center - half_extent).floor().max(Vec2::ZERO);
    let max = (center + half_extent).ceil().min(bounds);

    let minx = min.x() as usize;
    let maxx = max.x() as usize;
    let miny = min.y() as usize;
    let maxy = max.y() as usize;

    for y in miny..maxy {
        for x in minx..maxx {
            let delta = Vec2::new(x as f64, y as f64) - center + 0.5_f64;
            let local_delta = delta.rotate_by(sin, cos) * inv_radii;
            if local_delta.length2() <= 1.0 {
                frame[(x, y)] = style.fill();
            }
        }
    }
}

use engine_core::{Camera, Vec2};

pub fn world_to_pixel(point: Vec2, camera: Camera, width: usize, height: usize) -> Vec2 {
    let relative = (point - camera.pan()).rotate(-camera.tilt()) * camera.zoom();
    let center = Vec2::new(width as f64, height as f64) / 2.0;
    let flipped = relative * Vec2::new(1.0, -1.0);
    center + flipped
}

pub fn world_length_to_pixel(length: Vec2, camera: Camera) -> Vec2 {
    length * camera.zoom()
}

use std::fs;
use std::path::Path;

use engine_core::shape::{Circle, Shape};
use engine_core::{
    Angle, Animation, Camera, Color, Composition, Easing, Object, Scene, Style, Transform,
    TransformAnim, TransformTarget, Vec2,
};
use output_api::Output;
use output_ffmpeg::FfmpegOutput;
use renderer_api::Renderer;
use renderer_cpu::RendererCpu;

const WIDTH: usize = 800;
const HEIGHT: usize = 450;
const FRAMERATE: f64 = 30.0;
const DURATION: f64 = 4.0;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // A circle, starting at world-space origin, sliding to (3, 0) over DURATION seconds.
    let scene = Scene::Animated(
        Box::new(Scene::Object(Object::new(
            Shape::Circle(Circle::new(1.0)),
            Transform::default(),
            Style::new(Color::RED),
        ))),
        Animation::Single(TransformAnim::new(
            TransformTarget::default().position(Vec2::new(3.0, 0.0)),
            DURATION,
            Easing::Linear,
        )),
    );

    let camera = Camera::new(Vec2::ZERO, Vec2::splat(100.0), Angle::default());
    let composition = Composition::new(scene, camera);

    fs::create_dir_all("outputs")?;
    let output_path = Path::new("outputs/runthrough.mp4");

    let mut renderer = RendererCpu::new(WIDTH, HEIGHT);
    let mut output = FfmpegOutput::new(WIDTH, HEIGHT, FRAMERATE, output_path)?;

    let total_frames = (DURATION * FRAMERATE).round() as usize;

    for frame_index in 0..total_frames {
        let elapsed = frame_index as f64 / FRAMERATE;
        let resolved = composition.evaluate(elapsed);
        renderer.render(&resolved);
        output.write(renderer.frame())?;
    }

    output.finish()?;
    println!("Wrote {}", output_path.display());

    Ok(())
}

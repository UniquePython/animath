use std::fs;
use std::path::Path;

use output_api::Output;
use output_ffmpeg::FfmpegOutput;
use renderer_api::Renderer;
use renderer_cpu::RendererCpu;
use runthrough::earth_moon;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let examples = vec![earth_moon::create()];

    let dir = "outputs";
    fs::create_dir_all(dir)?;

    for example in examples {
        let name = example.name;
        let name = format!("{dir}/{name}.mp4");
        let path = Path::new(&name);

        let mut renderer = RendererCpu::new(example.width, example.height);
        let mut output =
            FfmpegOutput::new(example.width, example.height, example.frame_rate, path)?;

        let total_frames = (example.duration * example.frame_rate).round() as usize;

        for frame_index in 0..total_frames {
            let elapsed = frame_index as f64 / example.frame_rate;
            let resolved = example.composition.evaluate(elapsed);
            renderer.render(&resolved);
            output.write(renderer.frame())?;
        }

        output.finish()?;
        println!("Wrote {}", path.display());
    }

    Ok(())
}

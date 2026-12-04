use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};

use crate::FfmpegError;

pub struct FfmpegOutput {
    child: Child,
    stdin: Option<ChildStdin>,
    width: usize,
    height: usize,
}

impl FfmpegOutput {
    pub fn new(
        width: usize,
        height: usize,
        framerate: f64,
        output_path: impl AsRef<Path>,
    ) -> Result<Self, FfmpegError> {
        assert!(width > 0 && height > 0, "Video dimensions must be positive");
        assert!(
            framerate.is_finite() && framerate > 0.0,
            "Framerate must be a positive finite value"
        );

        let mut command = Command::new("ffmpeg");
        command
            .arg("-y") // overwrite output file without prompting (no terminal to confirm)
            .arg("-f")
            .arg("rawvideo") // tell ffmpeg: no container/header on this input, just raw bytes
            .arg("-pixel_format")
            .arg("rgba") // how to interpret each pixel's bytes — matches to_rgba_bytes()
            .arg("-video_size")
            .arg(format!("{width}x{height}"))
            .arg("-framerate")
            .arg(framerate.to_string())
            .arg("-i")
            .arg("-") // read this input from stdin
            .arg(output_path.as_ref()); // destination file

        command.stdin(Stdio::piped());

        let mut child = command.spawn()?;
        let stdin = child.stdin.take().expect("stdin was requested as piped");

        Ok(Self {
            child,
            stdin: Some(stdin),
            width,
            height,
        })
    }
}

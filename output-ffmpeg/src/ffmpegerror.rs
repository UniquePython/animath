use std::fmt;

#[derive(Debug)]
pub enum FfmpegError {
    Io(std::io::Error),
    ExitStatus(std::process::ExitStatus),
}

impl fmt::Display for FfmpegError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "ffmpeg I/O error: {err}"),
            Self::ExitStatus(status) => write!(f, "ffmpeg exited with {status}"),
        }
    }
}

impl std::error::Error for FfmpegError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::ExitStatus(_) => None,
        }
    }
}

impl From<std::io::Error> for FfmpegError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

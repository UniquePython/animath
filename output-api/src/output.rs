use renderer_api::FrameBuffer;

// `Drop` here isn't a `needs_drop`-style capability bound - it exists purely to force
// every `Output` impl to also provide an explicit `Drop` impl (for backends like ffmpeg
// that must reap a child process even if `finish` is never called). Hence the allow.
#[allow(drop_bounds)]
pub trait Output: Drop {
    type Error;
    type WriteSuccess;
    type FinishSuccess;

    fn write(&mut self, frame: &FrameBuffer) -> Result<Self::WriteSuccess, Self::Error>;
    fn finish(self) -> Result<Self::FinishSuccess, Self::Error>;
}

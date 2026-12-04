use engine_core::ResolvedObject;
use renderer_api::{FrameBuffer, Renderer};

pub struct RendererCpu {
    frame: FrameBuffer,
}

impl RendererCpu {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            frame: FrameBuffer::new(width, height),
        }
    }

    pub const fn frame(&self) -> &FrameBuffer {
        &self.frame
    }
}

impl Renderer for RendererCpu {
    type Output = ();

    fn render(&mut self, objects: &[ResolvedObject]) -> Self::Output {
        self.frame.clear();
        todo!("rasterize each object into self.frame")
    }
}

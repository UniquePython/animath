use crate::rasterize::rasterize;
use engine_core::ResolvedComposition;
use renderer_api::{FrameBuffer, Renderer};

#[derive(Debug, Clone, PartialEq, Eq)]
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

    fn render(&mut self, composition: &ResolvedComposition) -> Self::Output {
        self.frame.clear();
        for object in composition.objects() {
            rasterize(&mut self.frame, object, composition.camera());
        }
    }
}

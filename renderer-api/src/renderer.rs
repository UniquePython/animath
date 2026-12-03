use engine_core::ResolvedObject;

pub trait Renderer {
    type Output;
    fn render(&mut self, objects: &[ResolvedObject]) -> Self::Output;
}

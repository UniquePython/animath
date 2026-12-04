use engine_core::ResolvedComposition;

pub trait Renderer {
    type Output;
    fn render(&mut self, objects: &ResolvedComposition) -> Self::Output;
}

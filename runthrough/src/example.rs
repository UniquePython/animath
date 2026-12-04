use engine_core::Composition;

pub struct Example {
    pub name: &'static str,
    pub composition: Composition,
    pub width: usize,
    pub height: usize,
    pub frame_rate: f64,
    pub duration: f64,
}

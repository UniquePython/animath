#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Easing {
    Linear,
}

impl Easing {
    pub(crate) fn apply(&self, t: f64) -> f64 {
        match self {
            Easing::Linear => t,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Easing {
    Linear,
}

impl Easing {
    pub(crate) fn apply(&self, t: f64) -> f64 {
        match self {
            Easing::Linear => t,
        }
    }
}

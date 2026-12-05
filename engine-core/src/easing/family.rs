#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Linear,
    Quad,
}

impl Family {
    pub(super) fn ease_in(self, t: f64) -> f64 {
        match self {
            Self::Linear => t,
            Self::Quad => t * t,
        }
    }
}

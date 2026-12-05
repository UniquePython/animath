#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    In,
    Out,
    InOut,
}

impl Mode {
    pub(super) fn apply(self, t: f64, ease_in: impl Fn(f64) -> f64) -> f64 {
        match self {
            Self::In => ease_in(t),
            Self::Out => 1.0 - ease_in(1.0 - t),
            Self::InOut => {
                if t < 0.5 {
                    0.5 * ease_in(2.0 * t)
                } else {
                    1.0 - 0.5 * ease_in(2.0 * (1.0 - t))
                }
            }
        }
    }
}

mod family;
mod mode;

pub use family::Family;
pub use mode::Mode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Easing {
    Curve(Family, Mode),
}

impl Easing {
    pub const LINEAR: Self = Self::Curve(Family::Linear, Mode::In);
}

impl Easing {
    pub(crate) fn apply(self, t: f64) -> f64 {
        match self {
            Self::Curve(family, mode) => mode.apply(t, |t| family.ease_in(t)),
        }
    }
}

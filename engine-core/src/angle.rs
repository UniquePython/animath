use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub(crate) struct Angle {
    radians: f64,
}

impl Angle {
    pub(crate) const fn deg2rad(degrees: f64) -> f64 {
        degrees * PI / 180.0
    }

    pub(crate) const fn rad2deg(radians: f64) -> f64 {
        radians * 180.0 / PI
    }
}

impl Angle {
    pub(crate) const fn rad(value: f64) -> Self {
        Self { radians: value }
    }

    pub(crate) const fn deg(value: f64) -> Self {
        Self {
            radians: Self::deg2rad(value),
        }
    }

    pub(crate) const fn to_rad(self) -> f64 {
        self.radians
    }

    pub(crate) const fn to_deg(self) -> f64 {
        Self::rad2deg(self.radians)
    }
}

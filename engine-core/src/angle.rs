use std::f64::consts::PI;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub struct Angle {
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
    pub const fn rad(value: f64) -> Self {
        Self { radians: value }
    }

    pub const fn deg(value: f64) -> Self {
        Self {
            radians: Self::deg2rad(value),
        }
    }

    pub const fn to_rad(self) -> f64 {
        self.radians
    }

    pub const fn to_deg(self) -> f64 {
        Self::rad2deg(self.radians)
    }

    pub(crate) fn lerp(self, to: Self, factor: f64) -> Self {
        assert!(0.0 <= factor && factor <= 1.0);

        let mut diff = to.radians - self.radians;

        if diff > PI {
            diff -= 2.0 * PI;
        } else if diff < -PI {
            diff += 2.0 * PI;
        }

        Self::rad(self.radians + diff * factor)
    }

    pub fn normalize(self) -> Self {
        Self::rad(self.radians.rem_euclid(2.0 * PI))
    }
}

impl Add for Angle {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::rad(self.radians + rhs.radians)
    }
}

impl AddAssign for Angle {
    fn add_assign(&mut self, rhs: Self) {
        self.radians += rhs.radians;
    }
}

impl Sub for Angle {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::rad(self.radians - rhs.radians)
    }
}

impl SubAssign for Angle {
    fn sub_assign(&mut self, rhs: Self) {
        self.radians -= rhs.radians;
    }
}

impl Mul<f64> for Angle {
    type Output = Self;

    fn mul(self, rhs: f64) -> Self::Output {
        Self::rad(self.radians * rhs)
    }
}

impl MulAssign<f64> for Angle {
    fn mul_assign(&mut self, rhs: f64) {
        self.radians *= rhs;
    }
}

impl Div<f64> for Angle {
    type Output = Self;

    fn div(self, rhs: f64) -> Self::Output {
        Self::rad(self.radians / rhs)
    }
}

impl DivAssign<f64> for Angle {
    fn div_assign(&mut self, rhs: f64) {
        self.radians /= rhs;
    }
}

impl Neg for Angle {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::rad(-self.radians)
    }
}

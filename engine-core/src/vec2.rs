use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

use crate::angle::Angle;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2 {
    x: f64,
    y: f64,
}

impl Vec2 {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub const fn splat(value: f64) -> Self {
        Self::new(value, value)
    }

    pub const fn x(&self) -> f64 {
        self.x
    }

    pub const fn y(&self) -> f64 {
        self.y
    }

    pub(crate) fn lerp(self, to: Self, factor: f64) -> Self {
        assert!(
            0.0 <= factor && factor <= 1.0,
            "Interpolation factor must be in the range [0,1]"
        );
        self + (to - self) * factor
    }

    pub fn rotate_by(self, sin: f64, cos: f64) -> Self {
        Self::new(self.x * cos - self.y * sin, self.x * sin + self.y * cos)
    }

    pub fn rotate(self, angle: Angle) -> Self {
        let (sin, cos) = angle.to_rad().sin_cos();
        self.rotate_by(sin, cos)
    }

    pub fn floor(self) -> Self {
        Self::new(self.x.floor(), self.y.floor())
    }

    pub fn ceil(self) -> Self {
        Self::new(self.x.ceil(), self.y.ceil())
    }

    pub fn min(self, other: Self) -> Self {
        Self::new(self.x.min(other.x), self.y.min(other.y))
    }

    pub fn max(self, other: Self) -> Self {
        Self::new(self.x.max(other.x), self.y.max(other.y))
    }

    pub fn dot(self, other: Self) -> f64 {
        let product = self * other;
        product.x + product.y
    }

    pub fn length2(self) -> f64 {
        self.dot(self)
    }

    pub fn reciprocal(self) -> Self {
        Self::new(1.0 / self.x, 1.0 / self.y)
    }
}

impl Vec2 {
    pub const ZERO: Self = Self::splat(0.0);
    pub const ONE: Self = Self::splat(1.0);
    pub const RIGHT: Self = Self::new(1.0, 0.0);
    pub const LEFT: Self = Self::new(-1.0, 0.0);
    pub const UP: Self = Self::new(0.0, 1.0);
    pub const DOWN: Self = Self::new(0.0, -1.0);
}

// (T, T) -> Vec2
macro_rules! impl_from_tuple_for_vec2 {
    ($($t:ty),* $(,)?) => {
        $(
            impl From<($t, $t)> for Vec2 {
                fn from((x, y): ($t, $t)) -> Self {
                    Self::new(x as f64, y as f64)
                }
            }
        )*
    };
}

// [T; 2] -> Vec2
macro_rules! impl_from_array_for_vec2 {
    ($($t:ty),* $(,)?) => {
        $(
            impl From<[$t; 2]> for Vec2 {
                fn from([x, y]: [$t; 2]) -> Self {
                    Self::new(x as f64, y as f64)
                }
            }
        )*
    };
}

// T -> Vec2 (broadcast to both components, i.e. `splat`)
macro_rules! impl_from_scalar_for_vec2 {
    ($($t:ty),* $(,)?) => {
        $(
            impl From<$t> for Vec2 {
                fn from(value: $t) -> Self {
                    Self::splat(value as f64)
                }
            }
        )*
    };
}

impl_from_tuple_for_vec2!(f32, f64, i8, i16, i32, u8, u16, u32);
impl_from_array_for_vec2!(f32, f64, i8, i16, i32, u8, u16, u32);
impl_from_scalar_for_vec2!(f32, f64, i8, i16, i32, u8, u16, u32);

impl Add<Vec2> for Vec2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl AddAssign<Vec2> for Vec2 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Sub<Vec2> for Vec2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl SubAssign<Vec2> for Vec2 {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl Add<f64> for Vec2 {
    type Output = Self;

    fn add(self, rhs: f64) -> Self::Output {
        Self::new(self.x + rhs, self.y + rhs)
    }
}

impl AddAssign<f64> for Vec2 {
    fn add_assign(&mut self, rhs: f64) {
        self.x += rhs;
        self.y += rhs;
    }
}

impl Sub<f64> for Vec2 {
    type Output = Self;

    fn sub(self, rhs: f64) -> Self::Output {
        Self::new(self.x - rhs, self.y - rhs)
    }
}

impl SubAssign<f64> for Vec2 {
    fn sub_assign(&mut self, rhs: f64) {
        self.x -= rhs;
        self.y -= rhs;
    }
}

impl Mul<f64> for Vec2 {
    type Output = Self;

    fn mul(self, rhs: f64) -> Self::Output {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl MulAssign<f64> for Vec2 {
    fn mul_assign(&mut self, rhs: f64) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

impl Mul<Vec2> for Vec2 {
    type Output = Self;

    fn mul(self, rhs: Vec2) -> Self::Output {
        Self::new(self.x * rhs.x, self.y * rhs.y)
    }
}

impl MulAssign<Vec2> for Vec2 {
    fn mul_assign(&mut self, rhs: Vec2) {
        self.x *= rhs.x;
        self.y *= rhs.y;
    }
}

impl Div<f64> for Vec2 {
    type Output = Self;

    fn div(self, rhs: f64) -> Self::Output {
        Self::new(self.x / rhs, self.y / rhs)
    }
}

impl DivAssign<f64> for Vec2 {
    fn div_assign(&mut self, rhs: f64) {
        self.x /= rhs;
        self.y /= rhs;
    }
}

impl Div<Vec2> for Vec2 {
    type Output = Self;

    fn div(self, rhs: Vec2) -> Self::Output {
        Self::new(self.x / rhs.x, self.y / rhs.y)
    }
}

impl DivAssign<Vec2> for Vec2 {
    fn div_assign(&mut self, rhs: Vec2) {
        self.x /= rhs.x;
        self.y /= rhs.y;
    }
}

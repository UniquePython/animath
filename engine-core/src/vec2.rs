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

macro_rules! impl_op_scalar_for_vec2 {
    ($($trait:ident, $method:ident, $t:ty);* $(;)?) => {
        $(
            impl std::ops::$trait<$t> for Vec2 {
                type Output = Self;
                fn $method(self, rhs: $t) -> Self::Output {
                    std::ops::$trait::$method(self, rhs as f64)
                }
            }
        )*
    };
}

macro_rules! impl_op_assign_scalar_for_vec2 {
    ($($trait:ident, $method:ident, $t:ty);* $(;)?) => {
        $(
            impl std::ops::$trait<$t> for Vec2 {
                fn $method(&mut self, rhs: $t) {
                    std::ops::$trait::$method(self, rhs as f64);
                }
            }
        )*
    };
}

macro_rules! impl_op_tuple_for_vec2 {
    ($($trait:ident, $method:ident, $t:ty);* $(;)?) => {
        $(
            impl std::ops::$trait<($t, $t)> for Vec2 {
                type Output = Self;
                fn $method(self, (x, y): ($t, $t)) -> Self::Output {
                    std::ops::$trait::$method(self, Vec2::new(x as f64, y as f64))
                }
            }
        )*
    };
}

macro_rules! impl_op_array_for_vec2 {
    ($($trait:ident, $method:ident, $t:ty);* $(;)?) => {
        $(
            impl std::ops::$trait<[$t; 2]> for Vec2 {
                type Output = Self;
                fn $method(self, [x, y]: [$t; 2]) -> Self::Output {
                    std::ops::$trait::$method(self, Vec2::new(x as f64, y as f64))
                }
            }
        )*
    };
}

macro_rules! impl_op_assign_tuple_for_vec2 {
    ($($trait:ident, $method:ident, $t:ty);* $(;)?) => {
        $(
            impl std::ops::$trait<($t, $t)> for Vec2 {
                fn $method(&mut self, (x, y): ($t, $t)) {
                    std::ops::$trait::$method(self, Vec2::new(x as f64, y as f64));
                }
            }
        )*
    };
}

macro_rules! impl_op_assign_array_for_vec2 {
    ($($trait:ident, $method:ident, $t:ty);* $(;)?) => {
        $(
            impl std::ops::$trait<[$t; 2]> for Vec2 {
                fn $method(&mut self, [x, y]: [$t; 2]) {
                    std::ops::$trait::$method(self, Vec2::new(x as f64, y as f64));
                }
            }
        )*
    };
}

macro_rules! impl_op_scalar_reverse_for_vec2 {
    ($($trait:ident, $method:ident, $t:ty);* $(;)?) => {
        $(
            impl std::ops::$trait<Vec2> for $t {
                type Output = Vec2;
                fn $method(self, rhs: Vec2) -> Vec2 {
                    std::ops::$trait::$method(Vec2::splat(self as f64), rhs)
                }
            }
        )*
    };
}

macro_rules! impl_op_tuple_reverse_for_vec2 {
    ($($trait:ident, $method:ident, $t:ty);* $(;)?) => {
        $(
            impl std::ops::$trait<Vec2> for ($t, $t) {
                type Output = Vec2;
                fn $method(self, rhs: Vec2) -> Vec2 {
                    std::ops::$trait::$method(Vec2::new(self.0 as f64, self.1 as f64), rhs)
                }
            }
        )*
    };
}

macro_rules! impl_op_array_reverse_for_vec2 {
    ($($trait:ident, $method:ident, $t:ty);* $(;)?) => {
        $(
            impl std::ops::$trait<Vec2> for [$t; 2] {
                type Output = Vec2;
                fn $method(self, rhs: Vec2) -> Vec2 {
                    std::ops::$trait::$method(Vec2::new(self[0] as f64, self[1] as f64), rhs)
                }
            }
        )*
    };
}

impl_op_scalar_for_vec2! {
    Add, add, f32;      Add, add, i8;      Add, add, i16;      Add, add, i32;      Add, add, u8;      Add, add, u16;      Add, add, u32;
    Sub, sub, f32;      Sub, sub, i8;      Sub, sub, i16;      Sub, sub, i32;      Sub, sub, u8;      Sub, sub, u16;      Sub, sub, u32;
    Mul, mul, f32;      Mul, mul, i8;      Mul, mul, i16;      Mul, mul, i32;      Mul, mul, u8;      Mul, mul, u16;      Mul, mul, u32;
    Div, div, f32;      Div, div, i8;      Div, div, i16;      Div, div, i32;      Div, div, u8;      Div, div, u16;      Div, div, u32;
}

impl_op_assign_scalar_for_vec2! {
    AddAssign, add_assign, f32; AddAssign, add_assign, i8; AddAssign, add_assign, i16; AddAssign, add_assign, i32; AddAssign, add_assign, u8; AddAssign, add_assign, u16; AddAssign, add_assign, u32;
    SubAssign, sub_assign, f32; SubAssign, sub_assign, i8; SubAssign, sub_assign, i16; SubAssign, sub_assign, i32; SubAssign, sub_assign, u8; SubAssign, sub_assign, u16; SubAssign, sub_assign, u32;
    MulAssign, mul_assign, f32; MulAssign, mul_assign, i8; MulAssign, mul_assign, i16; MulAssign, mul_assign, i32; MulAssign, mul_assign, u8; MulAssign, mul_assign, u16; MulAssign, mul_assign, u32;
    DivAssign, div_assign, f32; DivAssign, div_assign, i8; DivAssign, div_assign, i16; DivAssign, div_assign, i32; DivAssign, div_assign, u8; DivAssign, div_assign, u16; DivAssign, div_assign, u32;
}

impl_op_tuple_for_vec2! {
    Add, add, f32;      Add, add, f64;      Add, add, i8;      Add, add, i16;      Add, add, i32;      Add, add, u8;      Add, add, u16;      Add, add, u32;
    Sub, sub, f32;      Sub, sub, f64;      Sub, sub, i8;      Sub, sub, i16;      Sub, sub, i32;      Sub, sub, u8;      Sub, sub, u16;      Sub, sub, u32;
    Mul, mul, f32;      Mul, mul, f64;      Mul, mul, i8;      Mul, mul, i16;      Mul, mul, i32;      Mul, mul, u8;      Mul, mul, u16;      Mul, mul, u32;
    Div, div, f32;      Div, div, f64;      Div, div, i8;      Div, div, i16;      Div, div, i32;      Div, div, u8;      Div, div, u16;      Div, div, u32;
}

impl_op_array_for_vec2! {
    Add, add, f32;      Add, add, f64;      Add, add, i8;      Add, add, i16;      Add, add, i32;      Add, add, u8;      Add, add, u16;      Add, add, u32;
    Sub, sub, f32;      Sub, sub, f64;      Sub, sub, i8;      Sub, sub, i16;      Sub, sub, i32;      Sub, sub, u8;      Sub, sub, u16;      Sub, sub, u32;
    Mul, mul, f32;      Mul, mul, f64;      Mul, mul, i8;      Mul, mul, i16;      Mul, mul, i32;      Mul, mul, u8;      Mul, mul, u16;      Mul, mul, u32;
    Div, div, f32;      Div, div, f64;      Div, div, i8;      Div, div, i16;      Div, div, i32;      Div, div, u8;      Div, div, u16;      Div, div, u32;
}

impl_op_assign_tuple_for_vec2! {
    AddAssign, add_assign, f32; AddAssign, add_assign, f64; AddAssign, add_assign, i8; AddAssign, add_assign, i16; AddAssign, add_assign, i32; AddAssign, add_assign, u8; AddAssign, add_assign, u16; AddAssign, add_assign, u32;
    SubAssign, sub_assign, f32; SubAssign, sub_assign, f64; SubAssign, sub_assign, i8; SubAssign, sub_assign, i16; SubAssign, sub_assign, i32; SubAssign, sub_assign, u8; SubAssign, sub_assign, u16; SubAssign, sub_assign, u32;
    MulAssign, mul_assign, f32; MulAssign, mul_assign, f64; MulAssign, mul_assign, i8; MulAssign, mul_assign, i16; MulAssign, mul_assign, i32; MulAssign, mul_assign, u8; MulAssign, mul_assign, u16; MulAssign, mul_assign, u32;
    DivAssign, div_assign, f32; DivAssign, div_assign, f64; DivAssign, div_assign, i8; DivAssign, div_assign, i16; DivAssign, div_assign, i32; DivAssign, div_assign, u8; DivAssign, div_assign, u16; DivAssign, div_assign, u32;
}

impl_op_assign_array_for_vec2! {
    AddAssign, add_assign, f32; AddAssign, add_assign, f64; AddAssign, add_assign, i8; AddAssign, add_assign, i16; AddAssign, add_assign, i32; AddAssign, add_assign, u8; AddAssign, add_assign, u16; AddAssign, add_assign, u32;
    SubAssign, sub_assign, f32; SubAssign, sub_assign, f64; SubAssign, sub_assign, i8; SubAssign, sub_assign, i16; SubAssign, sub_assign, i32; SubAssign, sub_assign, u8; SubAssign, sub_assign, u16; SubAssign, sub_assign, u32;
    MulAssign, mul_assign, f32; MulAssign, mul_assign, f64; MulAssign, mul_assign, i8; MulAssign, mul_assign, i16; MulAssign, mul_assign, i32; MulAssign, mul_assign, u8; MulAssign, mul_assign, u16; MulAssign, mul_assign, u32;
    DivAssign, div_assign, f32; DivAssign, div_assign, f64; DivAssign, div_assign, i8; DivAssign, div_assign, i16; DivAssign, div_assign, i32; DivAssign, div_assign, u8; DivAssign, div_assign, u16; DivAssign, div_assign, u32;
}

impl_op_scalar_reverse_for_vec2! {
    Add, add, f32;      Add, add, f64;      Add, add, i8;      Add, add, i16;      Add, add, i32;      Add, add, u8;      Add, add, u16;      Add, add, u32;
    Sub, sub, f32;      Sub, sub, f64;      Sub, sub, i8;      Sub, sub, i16;      Sub, sub, i32;      Sub, sub, u8;      Sub, sub, u16;      Sub, sub, u32;
    Mul, mul, f32;      Mul, mul, f64;      Mul, mul, i8;      Mul, mul, i16;      Mul, mul, i32;      Mul, mul, u8;      Mul, mul, u16;      Mul, mul, u32;
    Div, div, f32;      Div, div, f64;      Div, div, i8;      Div, div, i16;      Div, div, i32;      Div, div, u8;      Div, div, u16;      Div, div, u32;
}

impl_op_tuple_reverse_for_vec2! {
    Add, add, f32;      Add, add, f64;      Add, add, i8;      Add, add, i16;      Add, add, i32;      Add, add, u8;      Add, add, u16;      Add, add, u32;
    Sub, sub, f32;      Sub, sub, f64;      Sub, sub, i8;      Sub, sub, i16;      Sub, sub, i32;      Sub, sub, u8;      Sub, sub, u16;      Sub, sub, u32;
    Mul, mul, f32;      Mul, mul, f64;      Mul, mul, i8;      Mul, mul, i16;      Mul, mul, i32;      Mul, mul, u8;      Mul, mul, u16;      Mul, mul, u32;
    Div, div, f32;      Div, div, f64;      Div, div, i8;      Div, div, i16;      Div, div, i32;      Div, div, u8;      Div, div, u16;      Div, div, u32;
}

impl_op_array_reverse_for_vec2! {
    Add, add, f32;      Add, add, f64;      Add, add, i8;      Add, add, i16;      Add, add, i32;      Add, add, u8;      Add, add, u16;      Add, add, u32;
    Sub, sub, f32;      Sub, sub, f64;      Sub, sub, i8;      Sub, sub, i16;      Sub, sub, i32;      Sub, sub, u8;      Sub, sub, u16;      Sub, sub, u32;
    Mul, mul, f32;      Mul, mul, f64;      Mul, mul, i8;      Mul, mul, i16;      Mul, mul, i32;      Mul, mul, u8;      Mul, mul, u16;      Mul, mul, u32;
    Div, div, f32;      Div, div, f64;      Div, div, i8;      Div, div, i16;      Div, div, i32;      Div, div, u8;      Div, div, u16;      Div, div, u32;
}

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

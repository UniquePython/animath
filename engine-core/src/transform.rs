use crate::angle::Angle;
use crate::vec2::Vec2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Transform {
    position: Vec2,
    rotation: Angle,
    scale: Vec2,
}

impl Transform {
    pub(crate) const fn new(position: Vec2, rotation: Angle, scale: Vec2) -> Self {
        Self {
            position,
            rotation,
            scale,
        }
    }

    pub(crate) const fn position(&self) -> Vec2 {
        self.position
    }

    pub(crate) const fn rotation(&self) -> Angle {
        self.rotation
    }

    pub(crate) const fn scale(&self) -> Vec2 {
        self.scale
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self::new(Vec2::default(), Angle::default(), Vec2::new(1.0, 1.0))
    }
}

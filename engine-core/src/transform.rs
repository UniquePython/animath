use crate::angle::Angle;
use crate::vec2::Vec2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    position: Vec2,
    rotation: Angle,
    scale: Vec2,
}

impl Transform {
    pub const fn position(self) -> Vec2 {
        self.position
    }

    pub const fn rotation(self) -> Angle {
        self.rotation
    }

    pub const fn scale(self) -> Vec2 {
        self.scale
    }

    pub fn with_position(mut self, position: impl Into<Vec2>) -> Self {
        self.position = position.into();
        self
    }

    pub const fn with_rotation(mut self, rotation: Angle) -> Self {
        self.rotation = rotation;
        self
    }

    pub fn with_scale(mut self, scale: impl Into<Vec2>) -> Self {
        self.scale = scale.into();
        self
    }

    pub(crate) fn compose(self, child: Transform) -> Transform {
        let combined_rotation = self.rotation + child.rotation;
        let combined_scale = self.scale * child.scale;

        let scaled_position = self.scale * child.position;
        let rotated_position = scaled_position.rotate(self.rotation);
        let combined_position = self.position + rotated_position;

        Transform::default()
            .with_position(combined_position)
            .with_rotation(combined_rotation)
            .with_scale(combined_scale)
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            rotation: Angle::default(),
            scale: Vec2::ONE,
        }
    }
}

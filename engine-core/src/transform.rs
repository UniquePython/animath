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

    pub(crate) fn compose(self, child: Transform) -> Transform {
        let combined_rotation = self.rotation + child.rotation;
        let combined_scale = self.scale * child.scale;

        let scaled_position = self.scale * child.position;
        let rotated_position = scaled_position.rotate(self.rotation);
        let combined_position = self.position + rotated_position;

        Transform::new(combined_position, combined_rotation, combined_scale)
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self::new(Vec2::default(), Angle::default(), Vec2::new(1.0, 1.0))
    }
}

use crate::angle::Angle;
use crate::transform::Transform;
use crate::vec2::Vec2;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TransformTarget {
    position: Option<Vec2>,
    rotation: Option<Angle>,
    scale: Option<Vec2>,
}

impl TransformTarget {
    pub fn with_position(mut self, position: impl Into<Vec2>) -> Self {
        self.position = Some(position.into());
        self
    }

    pub const fn with_rotation(mut self, rotation: Angle) -> Self {
        self.rotation = Some(rotation);
        self
    }

    pub fn with_scale(mut self, scale: impl Into<Vec2>) -> Self {
        self.scale = Some(scale.into());
        self
    }

    pub(crate) fn resolve_at(&self, from: Transform, progress: f64) -> Transform {
        Transform::default()
            .with_position(match self.position {
                Some(target) => from.position().lerp(target, progress),
                None => from.position(),
            })
            .with_rotation(match self.rotation {
                Some(target) => from.rotation().lerp(target, progress),
                None => from.rotation(),
            })
            .with_scale(match self.scale {
                Some(target) => from.scale().lerp(target, progress),
                None => from.scale(),
            })
    }
}

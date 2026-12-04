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
    pub const fn position(mut self, position: Vec2) -> Self {
        self.position = Some(position);
        self
    }

    pub const fn rotation(mut self, rotation: Angle) -> Self {
        self.rotation = Some(rotation);
        self
    }

    pub const fn scale(mut self, scale: Vec2) -> Self {
        self.scale = Some(scale);
        self
    }

    pub(crate) fn resolve_at(&self, from: Transform, progress: f64) -> Transform {
        Transform::new(
            match self.position {
                Some(target) => from.position().lerp(target, progress),
                None => from.position(),
            },
            match self.rotation {
                Some(target) => from.rotation().lerp(target, progress),
                None => from.rotation(),
            },
            match self.scale {
                Some(target) => from.scale().lerp(target, progress),
                None => from.scale(),
            },
        )
    }
}

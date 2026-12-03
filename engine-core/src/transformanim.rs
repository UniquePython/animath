use crate::easing::Easing;
use crate::transform::Transform;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TransformAnim {
    to: Transform,
    duration: f64,
    easing: Easing,
}

impl TransformAnim {
    pub(crate) const fn new(to: Transform, duration: f64, easing: Easing) -> Self {
        assert!(
            duration.is_finite() && duration > 0.0,
            "Duration must be a positive finite value"
        );

        Self {
            to,
            duration,
            easing,
        }
    }

    pub(crate) const fn to(&self) -> Transform {
        self.to
    }

    pub(crate) const fn duration(&self) -> f64 {
        self.duration
    }

    pub(crate) const fn easing(&self) -> Easing {
        self.easing
    }

    pub(crate) fn transform_at(&self, from: Transform, elapsed: f64) -> Transform {
        let raw_progress = (elapsed / self.duration()).clamp(0.0, 1.0);
        let progress = self.easing().apply(raw_progress);

        Transform::new(
            from.position().lerp(self.to().position(), progress),
            from.rotation().lerp(self.to().rotation(), progress),
            from.scale().lerp(self.to().scale(), progress),
        )
    }
}

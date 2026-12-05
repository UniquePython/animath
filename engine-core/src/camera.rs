use crate::angle::Angle;
use crate::transform::Transform;
use crate::vec2::Vec2;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Camera {
    transform: Transform,
}

impl Camera {
    pub fn new(pan: impl Into<Vec2>, zoom: impl Into<Vec2>, tilt: Angle) -> Self {
        let pan = pan.into();
        let zoom = zoom.into();

        assert!(
            zoom.x().is_finite() && zoom.x() > 0.0,
            "Zoom must be a finite positive value"
        );
        assert!(
            zoom.y().is_finite() && zoom.y() > 0.0,
            "Zoom must be a finite positive value"
        );

        Self {
            transform: Transform::default()
                .with_position(pan)
                .with_rotation(tilt)
                .with_scale(zoom),
        }
    }

    pub(crate) const fn transform(self) -> Transform {
        self.transform
    }

    pub const fn pan(self) -> Vec2 {
        self.transform.position()
    }

    pub const fn tilt(self) -> Angle {
        self.transform.rotation()
    }

    pub const fn zoom(self) -> Vec2 {
        self.transform.scale()
    }
}

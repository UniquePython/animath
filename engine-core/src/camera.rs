use crate::angle::Angle;
use crate::transform::Transform;
use crate::vec2::Vec2;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Camera {
    transform: Transform,
}

impl Camera {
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

    pub fn with_pan(mut self, pan: impl Into<Vec2>) -> Self {
        self.transform = self.transform.with_position(pan);
        self
    }

    pub const fn with_tilt(mut self, tilt: Angle) -> Self {
        self.transform = self.transform.with_rotation(tilt);
        self
    }

    pub fn with_zoom(mut self, zoom: impl Into<Vec2>) -> Self {
        let zoom = zoom.into();
        Self::validate_zoom(zoom);
        self.transform = self.transform.with_scale(zoom);
        self
    }

    fn validate_zoom(zoom: Vec2) {
        assert!(
            zoom.x().is_finite() && zoom.x() > 0.0,
            "Zoom must be a finite positive value"
        );
        assert!(
            zoom.y().is_finite() && zoom.y() > 0.0,
            "Zoom must be a finite positive value"
        );
    }
}

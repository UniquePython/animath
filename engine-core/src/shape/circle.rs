#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Circle {
    radius: f64,
}

impl Circle {
    pub(crate) const fn new(radius: f64) -> Self {
        assert!(
            radius >= 0.0 && radius.is_finite(),
            "Radius must be a non-negative finite value"
        );

        Self { radius }
    }

    pub(crate) const fn radius(&self) -> f64 {
        self.radius
    }
}

impl Default for Circle {
    fn default() -> Self {
        Self::new(1.0)
    }
}

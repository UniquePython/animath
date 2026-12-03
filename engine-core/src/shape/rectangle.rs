#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Rectangle {
    width: f64,
    height: f64,
}

impl Rectangle {
    pub(crate) const fn new(width: f64, height: f64) -> Self {
        assert!(
            width >= 0.0 && width.is_finite(),
            "Width must be a non-negative finite value"
        );
        assert!(
            height >= 0.0 && height.is_finite(),
            "Height must be a non-negative finite value"
        );

        Self { width, height }
    }

    pub(crate) const fn width(&self) -> f64 {
        self.width
    }

    pub(crate) const fn height(&self) -> f64 {
        self.height
    }
}

impl Default for Rectangle {
    fn default() -> Self {
        Self::new(1.0, 1.0)
    }
}

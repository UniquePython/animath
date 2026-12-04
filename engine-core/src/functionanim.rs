use std::fmt;
use std::rc::Rc;

use crate::transform::Transform;

#[derive(Clone)]
pub struct FunctionAnim {
    duration: f64,
    func: Rc<dyn Fn(Transform, f64) -> Transform>,
}

impl FunctionAnim {
    pub fn new(duration: f64, func: impl Fn(Transform, f64) -> Transform + 'static) -> Self {
        assert!(
            duration.is_finite() && duration > 0.0,
            "Duration must be a positive finite value"
        );

        Self {
            duration,
            func: Rc::new(func),
        }
    }

    pub(crate) const fn duration(&self) -> f64 {
        self.duration
    }

    pub(crate) fn transform_at(&self, from: Transform, elapsed: f64) -> Transform {
        let clamped = elapsed.min(self.duration);
        (self.func)(from, clamped)
    }
}

impl fmt::Debug for FunctionAnim {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FunctionAnim")
            .field("duration", &self.duration)
            .finish_non_exhaustive() // the closure itself isn't printable
    }
}

impl PartialEq for FunctionAnim {
    fn eq(&self, other: &Self) -> bool {
        // Two FunctionAnims are only equal if they share the same closure
        // instance — there's no way to compare arbitrary closures for
        // behavioral equality.
        self.duration == other.duration && Rc::ptr_eq(&self.func, &other.func)
    }
}

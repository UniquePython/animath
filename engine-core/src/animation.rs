use crate::functionanim::FunctionAnim;
use crate::transform::Transform;
use crate::transformanim::TransformAnim;

#[derive(Debug, Clone, PartialEq)]
pub enum Animation {
    Single(TransformAnim),
    Function(FunctionAnim),
    Sequence(Vec<Animation>),
    Parallel(Vec<Animation>),
}

impl Animation {
    pub fn sequence(animations: impl IntoIterator<Item = Animation>) -> Self {
        Self::Sequence(animations.into_iter().collect())
    }

    pub fn parallel(animations: impl IntoIterator<Item = Animation>) -> Self {
        Self::Parallel(animations.into_iter().collect())
    }

    pub(crate) fn duration(&self) -> f64 {
        match self {
            Self::Single(tanim) => tanim.duration(),
            Self::Function(fanim) => fanim.duration(),
            Self::Sequence(children) => children.iter().map(Self::duration).sum(),
            Self::Parallel(children) => children.iter().map(Self::duration).fold(0.0, f64::max),
        }
    }

    pub(crate) fn transform_at(&self, from: Transform, elapsed: f64) -> Transform {
        assert!(
            elapsed >= 0.0 && elapsed.is_finite(),
            "Elapsed must be a non-negative finite value"
        );

        match self {
            Self::Single(tanim) => tanim.transform_at(from, elapsed),
            Self::Function(fanim) => fanim.transform_at(from, elapsed),
            Self::Sequence(children) => {
                let mut x = elapsed;
                let mut handoff = from;

                let (last_child, earlier_children) = children
                    .split_last()
                    .expect("Sequence must have at least one child");

                let child = 'outer: loop {
                    for child in earlier_children {
                        let duration = child.duration();

                        if x < duration {
                            break 'outer child;
                        }

                        handoff = child.transform_at(handoff, duration);
                        x -= duration;
                    }

                    x = last_child.duration();
                    break last_child;
                };

                child.transform_at(handoff, x)
            }
            Self::Parallel(children) => {
                assert!(
                    !children.is_empty(),
                    "Parallel must have at least one child"
                );
                children
                    .iter()
                    .fold(from, |acc, child| child.transform_at(acc, elapsed))
            }
        }
    }
}

impl From<TransformAnim> for Animation {
    fn from(tanim: TransformAnim) -> Self {
        Animation::Single(tanim)
    }
}

impl From<FunctionAnim> for Animation {
    fn from(fanim: FunctionAnim) -> Self {
        Animation::Function(fanim)
    }
}

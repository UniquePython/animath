use crate::transformanim::TransformAnim;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Animation {
    Single(TransformAnim),
    Sequence(Vec<Animation>),
    Parallel(Vec<Animation>),
}

impl Animation {
    pub(crate) fn duration(&self) -> f64 {
        match self {
            Animation::Single(tanim) => tanim.duration(),
            Animation::Sequence(children) => children.iter().map(Animation::duration).sum(),
            Animation::Parallel(children) => {
                children.iter().map(Animation::duration).fold(0.0, f64::max)
            }
        }
    }
}

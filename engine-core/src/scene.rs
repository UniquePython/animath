use crate::animation::Animation;
use crate::object::Object;
use crate::resolvedobject::ResolvedObject;
use crate::transform::Transform;

#[derive(Debug, Clone, PartialEq)]
pub enum Scene {
    Object(Object),
    Group(Vec<Scene>),
    Animated(Box<Scene>, Animation),
}

impl Scene {
    pub fn evaluate(&self, origin: Transform, elapsed: f64) -> Vec<ResolvedObject> {
        match self {
            Self::Object(object) => vec![ResolvedObject::new(
                object.shape(),
                origin.compose(object.transform()),
                object.style(),
            )],
            Self::Group(children) => children
                .iter()
                .flat_map(|child| child.evaluate(origin, elapsed))
                .collect(),
            Self::Animated(inner, animation) => inner.evaluate(
                origin.compose(animation.transform_at(Transform::default(), elapsed)),
                elapsed,
            ),
        }
    }
}

use crate::object::Object;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Scene {
    Object(Object),
    Group(Vec<Scene>),
}

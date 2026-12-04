use crate::camera::Camera;
use crate::resolvedobject::ResolvedObject;

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedComposition {
    objects: Vec<ResolvedObject>,
    camera: Camera,
}

impl ResolvedComposition {
    pub(crate) fn new(objects: impl IntoIterator<Item = ResolvedObject>, camera: Camera) -> Self {
        Self {
            objects: objects.into_iter().collect(),
            camera,
        }
    }

    pub fn objects(&self) -> &[ResolvedObject] {
        &self.objects
    }

    pub const fn camera(&self) -> Camera {
        self.camera
    }
}

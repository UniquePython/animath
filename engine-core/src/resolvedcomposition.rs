use crate::camera::Camera;
use crate::resolvedobject::ResolvedObject;

#[derive(Debug, Clone)]
pub struct ResolvedComposition {
    objects: Vec<ResolvedObject>,
    camera: Camera,
}

impl ResolvedComposition {
    pub(crate) const fn new(objects: Vec<ResolvedObject>, camera: Camera) -> Self {
        Self { objects, camera }
    }

    pub fn objects(&self) -> &[ResolvedObject] {
        &self.objects
    }

    pub const fn camera(&self) -> Camera {
        self.camera
    }
}

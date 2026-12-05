use crate::animation::Animation;
use crate::camera::Camera;

#[derive(Debug, Clone, PartialEq)]
pub struct AnimatedCamera {
    camera: Camera,
    animation: Option<Animation>,
}

impl AnimatedCamera {
    pub const fn new(camera: Camera, animation: Option<Animation>) -> Self {
        Self { camera, animation }
    }

    pub(crate) fn camera_at(&self, elapsed: f64) -> Camera {
        match &self.animation {
            Some(animation) => {
                let transform = animation.transform_at(self.camera.transform(), elapsed);
                Camera::default()
                    .with_pan(transform.position())
                    .with_tilt(transform.rotation())
                    .with_zoom(transform.scale())
            }
            None => self.camera,
        }
    }
}

impl From<Camera> for AnimatedCamera {
    fn from(camera: Camera) -> Self {
        Self::new(camera, None)
    }
}

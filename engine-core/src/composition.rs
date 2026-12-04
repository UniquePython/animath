use crate::animatedcamera::AnimatedCamera;
use crate::resolvedcomposition::ResolvedComposition;
use crate::scene::Scene;
use crate::transform::Transform;

#[derive(Debug, Clone, PartialEq)]
pub struct Composition {
    scene: Scene,
    camera: AnimatedCamera,
}

impl Composition {
    pub fn new(scene: impl Into<Scene>, camera: impl Into<AnimatedCamera>) -> Self {
        Self {
            scene: scene.into(),
            camera: camera.into(),
        }
    }

    pub fn evaluate(&self, elapsed: f64) -> ResolvedComposition {
        let camera = self.camera.camera_at(elapsed);
        let objects = self.scene.evaluate(Transform::default(), elapsed);
        ResolvedComposition::new(objects, camera)
    }
}

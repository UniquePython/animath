use crate::animatedcamera::AnimatedCamera;
use crate::resolvedcomposition::ResolvedComposition;
use crate::scene::Scene;
use crate::transform::Transform;

pub struct Composition {
    scene: Scene,
    camera: AnimatedCamera,
}

impl Composition {
    pub const fn new(scene: Scene, camera: AnimatedCamera) -> Self {
        Self { scene, camera }
    }

    pub fn evaluate(&self, elapsed: f64) -> ResolvedComposition {
        let camera = self.camera.camera_at(elapsed);
        let objects = self.scene.evaluate(Transform::default(), elapsed);
        ResolvedComposition::new(objects, camera)
    }
}

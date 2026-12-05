use engine_core::{
    Angle, Animation, Camera, Color, Composition, FunctionAnim, Object, Scene, Style, Transform,
    Vec2, shape::Circle,
};

use crate::Example;

const WIDTH: usize = 600;
const HEIGHT: usize = 600;
const FRAMERATE: f64 = 30.0;
const DURATION: f64 = 20.0;

const EARTH_RADIUS: f64 = 10.0;
const EARTH_COLOR: Color = Color::opaque(40, 122, 184);

const MOON_RADIUS: f64 = 3.0;
const MOON_COLOR: Color = Color::opaque(218, 238, 242);

const ORBIT_DISTANCE: f64 = 300.0;
const ORBIT_RADIUS: f64 = ORBIT_DISTANCE - MOON_RADIUS;

pub fn create() -> Example {
    let earth = Object::new(Circle::new(EARTH_RADIUS))
        .with_transform(Transform::default().with_position(0))
        .with_style(Style::new(EARTH_COLOR));

    let moon = Object::new(Circle::new(MOON_RADIUS))
        .with_transform(Transform::default().with_position((0.0, ORBIT_RADIUS)))
        .with_style(Style::new(MOON_COLOR));

    let orbit_animation = Animation::Function(FunctionAnim::new(DURATION, |_, elapsed| {
        let angle = 2.0 * std::f64::consts::PI * elapsed / DURATION;
        Transform::default().with_rotation(-Angle::rad(angle))
    }));

    let solar_system = Scene::Group(vec![Scene::Object(earth), Scene::Object(moon)]);
    let scene = Scene::animated(solar_system, orbit_animation);

    let camera = Camera::new(Vec2::ZERO, 1, Angle::default());
    let composition = Composition::new(scene, camera);

    Example {
        name: "earth-moon",
        composition,
        width: WIDTH,
        height: HEIGHT,
        frame_rate: FRAMERATE,
        duration: DURATION,
    }
}

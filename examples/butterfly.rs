mod common;

use std::{f64::consts::PI, io};

use common::*;
use zl_primitives::Color;
use zl_scene::{
    Animation, BuiltInFn, Construction, Easing, Expr, LineStyle, ObjectStyle, Property, Scene,
    Step, Value,
};

const DRAWING_DURATION: f64 = 8.0;
const CAMERA_Y: f64 = 0.66;
const CAMERA_EXTENT: f64 = 6.5;

const WING_BLUE: Color = Color {
    r: 0x00,
    g: 0x9D,
    b: 0xFF,
    a: 255,
};

const WING_VIOLET: Color = Color {
    r: 0x62,
    g: 0x00,
    b: 0xFF,
    a: 255,
};

fn sin(angle: Expr) -> Expr {
    call(BuiltInFn::Sin, vec![angle])
}

fn cos(angle: Expr) -> Expr {
    call(BuiltInFn::Cos, vec![angle])
}

fn exp(power: Expr) -> Expr {
    call(BuiltInFn::Exp, vec![power])
}

fn butterfly_point(t: Expr) -> Expr {
    let radius = sub(
        exp(cos(t.clone())),
        mul(real(2.0), cos(mul(real(4.0), t.clone()))),
    );
    vector_of(mul(sin(t.clone()), radius.clone()), mul(cos(t), radius))
}

pub fn butterfly_scene() -> Scene {
    let mut scene = Scene::new();
    scene.set_canvas(night_canvas());

    let camera = scene.add(object(
        "camera",
        Construction::Camera {
            center: vector(0.0, CAMERA_Y, 0.0),
            extent: real(CAMERA_EXTENT),
        },
        ObjectStyle::default(),
    ));
    scene.set_active_camera(Some(camera));

    let progress = scene.add(number("progress", 0.0));
    scene.add(object(
        "blue half",
        Construction::Curve {
            variable: "t".to_string(),
            position: butterfly_point(variable("t")),
            from: real(0.0),
            to: value(progress),
        },
        colored(WING_BLUE, LineStyle::Solid),
    ));
    scene.add(object(
        "violet half",
        Construction::Curve {
            variable: "t".to_string(),
            position: butterfly_point(variable("t")),
            from: sub(real(0.0), value(progress)),
            to: real(0.0),
        },
        colored(WING_VIOLET, LineStyle::Solid),
    ));

    scene.add_step(Step {
        animations: Vec::new(),
        pause: 0.5,
    });
    scene.add_step(Step {
        animations: vec![Animation {
            object: progress,
            property: Property::Value,
            to: Value::Real(PI),
            duration: DRAWING_DURATION,
            delay: 0.0,
            easing: Easing::Linear,
        }],
        pause: 2.0,
    });
    scene
}

fn main() -> io::Result<()> {
    save_and_export(&butterfly_scene(), "butterfly")
}

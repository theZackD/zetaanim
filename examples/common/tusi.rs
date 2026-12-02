use std::f64::consts::TAU;

use zl_primitives::Color;
use zl_scene::{
    Animation, BuiltInFn, Construction, Easing, Expr, LineStyle, ObjectId, ObjectStyle, Property,
    Scene, Step, Value,
};

use super::*;

pub const OUTER_RADIUS: f64 = 3.0;
pub const INNER_RADIUS: f64 = OUTER_RADIUS / 2.0;
const NUCLEUS_RADIUS: f64 = 0.25;
const TURN_DURATION: f64 = 8.0;
const VANISH_DURATION: f64 = 1.0;
const TRACE_WIDTH: f64 = 3.0;

const YELLOW: Color = Color {
    r: 245,
    g: 205,
    b: 50,
    a: 255,
};

const TRACE_BLUE: Color = Color {
    r: 70,
    g: 150,
    b: 255,
    a: 255,
};

const POINT_GREEN: Color = Color {
    r: 60,
    g: 200,
    b: 110,
    a: 255,
};

const NUCLEUS_RED: Color = Color {
    r: 235,
    g: 90,
    b: 60,
    a: 255,
};

pub struct Tusi {
    pub point_count: u32,
    pub point_distance: f64,
    pub nucleus: bool,
    pub turns: u32,
}

fn cos(angle: Expr) -> Expr {
    call(BuiltInFn::Cos, vec![angle])
}

fn sin(angle: Expr) -> Expr {
    call(BuiltInFn::Sin, vec![angle])
}

fn inner_center(angle: Expr) -> (Expr, Expr) {
    let distance = OUTER_RADIUS - INNER_RADIUS;
    (
        mul(real(distance), cos(angle.clone())),
        mul(real(distance), sin(angle)),
    )
}

fn rolling_point(angle: Expr, offset: f64, distance: f64) -> (Expr, Expr) {
    let (center_x, center_y) = inner_center(angle.clone());
    let spin = sub(real(offset), angle);
    (
        add(center_x, mul(real(distance), cos(spin.clone()))),
        add(center_y, mul(real(distance), sin(spin))),
    )
}

fn shrink(circle: ObjectId) -> Animation {
    Animation {
        object: circle,
        property: Property::Radius,
        to: Value::Real(0.0),
        duration: VANISH_DURATION,
        delay: 0.0,
        easing: Easing::Smooth,
    }
}

pub fn tusi_scene(tusi: &Tusi) -> Scene {
    let mut scene = Scene::new();
    scene.set_canvas(night_canvas());

    let theta = scene.add(number("theta", 0.0));
    if tusi.nucleus {
        scene.add(object(
            "nucleus",
            Construction::Circle {
                center: vector(0.0, 0.0, 0.0),
                radius: real(NUCLEUS_RADIUS),
            },
            ObjectStyle {
                color: Some(NUCLEUS_RED),
                fill: Some(NUCLEUS_RED),
                ..ObjectStyle::default()
            },
        ));
    }
    let outer = scene.add(object(
        "outer circle",
        Construction::Circle {
            center: vector(0.0, 0.0, 0.0),
            radius: real(OUTER_RADIUS),
        },
        colored(WHITE, LineStyle::Solid),
    ));
    let (center_x, center_y) = inner_center(value(theta));
    let inner = scene.add(object(
        "inner circle",
        Construction::Circle {
            center: vector_of(center_x, center_y),
            radius: real(INNER_RADIUS),
        },
        colored(YELLOW, LineStyle::Solid),
    ));

    let spacing = TAU / f64::from(tusi.point_count);
    for index in 0..tusi.point_count {
        let offset = f64::from(index) * spacing;
        let (trace_x, trace_y) = rolling_point(variable("s"), offset, tusi.point_distance);
        scene.add(object(
            &format!("trace {}", index + 1),
            Construction::Curve {
                variable: "s".to_string(),
                position: vector_of(trace_x, trace_y),
                from: real(0.0),
                to: value(theta),
            },
            styled(TRACE_BLUE, LineStyle::Solid, TRACE_WIDTH),
        ));
    }
    for index in 0..tusi.point_count {
        let offset = f64::from(index) * spacing;
        let (point_x, point_y) = rolling_point(value(theta), offset, tusi.point_distance);
        scene.add(point_at(
            &format!("point {}", index + 1),
            point_x,
            point_y,
            ObjectStyle {
                color: Some(POINT_GREEN),
                ..ObjectStyle::default()
            },
        ));
    }

    scene.add_step(Step {
        animations: Vec::new(),
        pause: 0.5,
    });
    scene.add_step(Step {
        animations: vec![Animation {
            object: theta,
            property: Property::Value,
            to: Value::Real(TAU * f64::from(tusi.turns)),
            duration: TURN_DURATION * f64::from(tusi.turns),
            delay: 0.0,
            easing: Easing::Linear,
        }],
        pause: 0.5,
    });
    scene.add_step(Step {
        animations: vec![shrink(outer), shrink(inner)],
        pause: 2.0,
    });
    scene
}

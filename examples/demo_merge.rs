mod common;

use std::{
    f64::consts::{FRAC_PI_2, TAU},
    io,
    path::Path,
};

use common::*;
use glam::DVec3;
use zl_scene::{
    Animation, BuiltInFn, Construction, Easing, Expr, LineStyle, ObjectId, ObjectStyle, Property,
    Scene, Step, Value,
};

const CENTER_X: f64 = -5.0;
const CENTER_Y: f64 = 2.6;
const RADIUS: f64 = 1.0;
const STRETCH: f64 = 0.41;
const TURNS: f64 = 2.0;
const SINE_START: f64 = -3.4;
const COSINE_START: f64 = 1.3;
const ARC_RADIUS: f64 = 0.3;
const SMALL_TICK: f64 = 0.06;
const LARGE_TICK: f64 = 0.12;
const GUIDE_WIDTH: f64 = 2.0;
const TAIL: f64 = 0.3;
const REACH: f64 = RADIUS + 0.3;
const ASPECT: f64 = 16.0 / 9.0;
const VIEW_EXTENT: f64 = 8.0;
const BLOCK_LEFT: f64 = CENTER_X - REACH;
const BLOCK_RIGHT: f64 = SINE_START + STRETCH * TURNS * TAU + TAIL;
const BLOCK_X: f64 = (BLOCK_LEFT + BLOCK_RIGHT) / 2.0;
const BLOCK_Y: f64 = CENTER_Y;
const FOCUS_EXTENT: f64 = (BLOCK_RIGHT - BLOCK_LEFT) / (0.85 * ASPECT);
const FOCUS_DURATION: f64 = 2.5;

fn cos(angle: Expr) -> Expr {
    call(BuiltInFn::Cos, vec![angle])
}

fn sin(angle: Expr) -> Expr {
    call(BuiltInFn::Sin, vec![angle])
}

fn tick_length(k: u32) -> f64 {
    if k.is_multiple_of(2) {
        LARGE_TICK
    } else {
        SMALL_TICK
    }
}

fn value_ticks() -> [(f64, f64); 4] {
    [
        (-RADIUS, LARGE_TICK),
        (-RADIUS / 2.0, SMALL_TICK),
        (RADIUS / 2.0, SMALL_TICK),
        (RADIUS, LARGE_TICK),
    ]
}

fn length() -> f64 {
    STRETCH * TURNS * TAU
}

fn place(merge: ObjectId, u: Expr, v: Expr) -> (Expr, Expr) {
    let turn = || mul(value(merge), real(FRAC_PI_2));
    let pivot_x = add(
        real(CENTER_X),
        mul(value(merge), real(SINE_START - CENTER_X)),
    );
    let pivot_y = add(
        real(COSINE_START),
        mul(value(merge), real(CENTER_Y - COSINE_START)),
    );
    let x = add(
        pivot_x,
        sub(mul(u.clone(), cos(turn())), mul(v.clone(), sin(turn()))),
    );
    let y = add(pivot_y, add(mul(u, sin(turn())), mul(v, cos(turn()))));
    (x, y)
}

fn guide(scene: &mut Scene, name: &str, start: (f64, f64), end: (f64, f64)) {
    axis_line(scene, name, start, end, GUIDE_WIDTH);
}

fn moving_guide(
    scene: &mut Scene,
    merge: ObjectId,
    name: &str,
    start: (f64, f64),
    end: (f64, f64),
) {
    let (start_x, start_y) = place(merge, real(start.0), real(start.1));
    let (end_x, end_y) = place(merge, real(end.0), real(end.1));
    scene.add(object(
        name,
        Construction::Segment {
            start: vector_of(start_x, start_y),
            end: vector_of(end_x, end_y),
        },
        styled(GRAY, LineStyle::Solid, GUIDE_WIDTH),
    ));
}

fn circle_and_sine_guides(scene: &mut Scene) {
    guide(
        scene,
        "diameter_h",
        (CENTER_X - REACH, CENTER_Y),
        (CENTER_X + REACH, CENTER_Y),
    );
    guide(
        scene,
        "diameter_v",
        (CENTER_X, CENTER_Y - RADIUS - 0.15),
        (CENTER_X, CENTER_Y + REACH),
    );
    guide(
        scene,
        "sineaxis_t",
        (SINE_START, CENTER_Y),
        (SINE_START + length() + TAIL, CENTER_Y),
    );
    guide(
        scene,
        "sineaxis_v",
        (SINE_START, CENTER_Y - REACH),
        (SINE_START, CENTER_Y + REACH),
    );
    let count = (4.0 * TURNS) as u32;
    for k in 1..=count {
        let x = SINE_START + STRETCH * f64::from(k) * FRAC_PI_2;
        let tick = tick_length(k);
        guide(
            scene,
            &format!("sinetick_{k}"),
            (x, CENTER_Y - tick),
            (x, CENTER_Y + tick),
        );
    }
    for (number, (offset, tick)) in (count + 1..).zip(value_ticks()) {
        let y = CENTER_Y + offset;
        guide(
            scene,
            &format!("sinetick_{number}"),
            (SINE_START - tick, y),
            (SINE_START + tick, y),
        );
    }
}

fn cosine_guides(scene: &mut Scene, merge: ObjectId) {
    moving_guide(
        scene,
        merge,
        "cosineaxis_t",
        (0.0, 0.0),
        (0.0, -(length() + TAIL)),
    );
    moving_guide(scene, merge, "cosineaxis_v", (-REACH, 0.0), (REACH, 0.0));
    let count = (4.0 * TURNS) as u32;
    for k in 1..=count {
        let v = -STRETCH * f64::from(k) * FRAC_PI_2;
        let tick = tick_length(k);
        let name = format!("cosinetick_{k}");
        moving_guide(scene, merge, &name, (-tick, v), (tick, v));
    }
    for (number, (u, tick)) in (count + 1..).zip(value_ticks()) {
        let name = format!("cosinetick_{number}");
        moving_guide(scene, merge, &name, (u, -tick), (u, tick));
    }
}

fn animation(
    object: ObjectId,
    property: Property,
    to: Value,
    duration: f64,
    easing: Easing,
) -> Animation {
    Animation {
        object,
        property,
        to,
        duration,
        delay: 0.0,
        easing,
    }
}

fn animate(object: ObjectId, to: f64, duration: f64, easing: Easing, pause: f64) -> Step {
    Step {
        animations: vec![animation(
            object,
            Property::Value,
            Value::Real(to),
            duration,
            easing,
        )],
        pause,
    }
}

fn focus_on_the_circle_and_the_sine(camera: ObjectId) -> Step {
    Step {
        animations: vec![
            animation(
                camera,
                Property::Center,
                Value::Vector(DVec3::new(BLOCK_X, BLOCK_Y, 0.0)),
                FOCUS_DURATION,
                Easing::Smooth,
            ),
            animation(
                camera,
                Property::Extent,
                Value::Real(FOCUS_EXTENT),
                FOCUS_DURATION,
                Easing::Smooth,
            ),
        ],
        pause: 2.0,
    }
}

pub fn demo_scene() -> Scene {
    let mut scene = Scene::new();
    let alpha = scene.add(number("alpha", 0.0));
    let merge = scene.add(number("merge", 0.0));
    let camera = scene.add(object(
        "camera",
        Construction::Camera {
            center: vector(0.0, 0.0, 0.0),
            extent: real(VIEW_EXTENT),
        },
        ObjectStyle::default(),
    ));
    scene.set_active_camera(Some(camera));
    let p_x = || add(real(CENTER_X), mul(real(RADIUS), cos(value(alpha))));
    let p_y = || add(real(CENTER_Y), mul(real(RADIUS), sin(value(alpha))));
    let sine_head = || add(real(SINE_START), mul(real(STRETCH), value(alpha)));
    let cosine_head = || {
        place(
            merge,
            mul(real(RADIUS), cos(value(alpha))),
            mul(real(-STRETCH), value(alpha)),
        )
    };

    circle_and_sine_guides(&mut scene);
    cosine_guides(&mut scene, merge);
    scene.add(object(
        "circle",
        Construction::Circle {
            center: vector(CENTER_X, CENTER_Y, 0.0),
            radius: real(RADIUS),
        },
        colored(BLUE, LineStyle::Solid),
    ));
    scene.add(object(
        "angle",
        Construction::Curve {
            variable: "t".to_string(),
            position: vector_of(
                add(real(CENTER_X), mul(real(ARC_RADIUS), cos(variable("t")))),
                add(real(CENTER_Y), mul(real(ARC_RADIUS), sin(variable("t")))),
            ),
            from: real(0.0),
            to: call(BuiltInFn::Mod, vec![value(alpha), real(TAU)]),
        },
        colored(ORANGE, LineStyle::Solid),
    ));
    scene.add(object(
        "sine",
        Construction::Graph {
            variable: "x".to_string(),
            expression: add(
                real(CENTER_Y),
                mul(
                    real(RADIUS),
                    sin(div(sub(variable("x"), real(SINE_START)), real(STRETCH))),
                ),
            ),
            from: real(SINE_START),
            to: sine_head(),
        },
        colored(GREEN, LineStyle::Solid),
    ));
    let (cosine_x, cosine_y) = place(
        merge,
        mul(real(RADIUS), cos(variable("s"))),
        mul(real(-STRETCH), variable("s")),
    );
    scene.add(object(
        "cosine",
        Construction::Curve {
            variable: "s".to_string(),
            position: vector_of(cosine_x, cosine_y),
            from: real(0.0),
            to: value(alpha),
        },
        colored(PURPLE, LineStyle::Solid),
    ));

    let center = scene.add(free_point("C", CENTER_X, CENTER_Y));
    let p = scene.add(point_at(
        "P",
        p_x(),
        p_y(),
        colored(ORANGE, LineStyle::Solid),
    ));
    let sine_point = scene.add(point_at(
        "Q",
        sine_head(),
        p_y(),
        colored(GREEN, LineStyle::Solid),
    ));
    let (head_x, head_y) = cosine_head();
    scene.add(point_at(
        "R",
        head_x,
        head_y,
        colored(PURPLE, LineStyle::Solid),
    ));
    scene.add(segment(
        "[CP]",
        center,
        p,
        colored(ORANGE, LineStyle::Solid),
    ));
    scene.add(segment(
        "[PQ]",
        p,
        sine_point,
        colored(GRAY, LineStyle::Dashed),
    ));
    let (head_x, head_y) = cosine_head();
    let (end_x, end_y) = cosine_head();
    scene.add(object(
        "[PR]",
        Construction::Segment {
            start: vector_of(
                add(p_x(), mul(value(merge), sub(head_x, p_x()))),
                add(p_y(), mul(value(merge), sub(head_y, p_y()))),
            ),
            end: vector_of(end_x, end_y),
        },
        colored(GRAY, LineStyle::Dashed),
    ));

    scene.add_step(Step {
        animations: Vec::new(),
        pause: 0.5,
    });
    scene.add_step(animate(
        alpha,
        TURNS * TAU,
        5.0 * TURNS,
        Easing::Linear,
        0.5,
    ));
    scene.add_step(animate(merge, 1.0, 3.0, Easing::Smooth, 0.5));
    scene.add_step(focus_on_the_circle_and_the_sine(camera));
    scene
}

fn main() -> io::Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("demo_merge.zl");
    demo_scene().save(&path)?;
    println!("{}", path.display());
    let loaded = Scene::load(&path)?;
    export_video(&loaded, "demo_merge.mp4", 720, 60)
}

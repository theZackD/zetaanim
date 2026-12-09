use super::*;
use zl_scene::{DVec3, Value};

#[test]
fn a_segment_on_screen_is_measured_from_start_to_end() {
    let value = ObjectValue::Segment {
        start: DVec3::ZERO,
        end: DVec3::new(2.0, 0.0, 0.0),
    };
    let canvas = Scene::new().canvas();
    let line = Line::of(&value, Camera::default(), &canvas).unwrap();
    assert_eq!(line.scale(), 270.0);
    assert_eq!(line.at(0.0), DVec2::new(960.0, 540.0));
    assert_eq!(line.at(0.5), DVec2::new(1095.0, 540.0));
    assert_eq!(line.at(1.0), DVec2::new(1230.0, 540.0));
}

#[test]
fn a_circle_on_screen_turns_upward_with_its_angle() {
    let value = ObjectValue::Circle {
        center: DVec3::ZERO,
        radius: 1.0,
    };
    let canvas = Scene::new().canvas();
    let line = Line::of(&value, Camera::default(), &canvas).unwrap();
    assert_eq!(line.scale(), 135.0);
    assert_eq!(line.at(0.0), DVec2::new(1095.0, 540.0));
    let up = line.at(std::f64::consts::FRAC_PI_2);
    assert!(
        (up.x - 960.0).abs() < 1e-9 && (up.y - 405.0).abs() < 1e-9,
        "{up}"
    );
}

#[test]
fn only_segments_and_circles_are_lines() {
    let canvas = Scene::new().canvas();
    let others = [
        ObjectValue::Number(Value::Real(1.0)),
        ObjectValue::Point(DVec3::ZERO),
        ObjectValue::Curve { from: 0.0, to: 1.0 },
        ObjectValue::Camera {
            center: DVec3::ZERO,
            extent: 8.0,
        },
    ];
    for value in others {
        assert_eq!(
            Line::of(&value, Camera::default(), &canvas),
            None,
            "{value:?}"
        );
    }
}

#[test]
fn only_drawn_points_segments_and_circles_have_an_outline() {
    use zl_scene::{Construction, Expr, Object, ObjectStyle, Origin};
    let object = |construction: Construction, style: ObjectStyle| Object {
        name: "O".to_string(),
        origin: Origin::Mouse,
        construction,
        style,
    };
    let at = |x: f64| Expr::Constant(Value::Vector(DVec3::new(x, 0.0, 0.0)));
    let mut scene = Scene::new();
    let point = scene.add(object(
        Construction::Point { position: at(0.0) },
        ObjectStyle::default(),
    ));
    let hidden = scene.add(object(
        Construction::Point { position: at(1.0) },
        ObjectStyle {
            point_radius: 0.0,
            ..ObjectStyle::default()
        },
    ));
    let segment = scene.add(object(
        Construction::Segment {
            start: at(0.0),
            end: at(2.0),
        },
        ObjectStyle::default(),
    ));
    let number = scene.add(object(
        Construction::Number {
            value: Expr::Constant(Value::Real(1.0)),
        },
        ObjectStyle::default(),
    ));
    let evaluated = scene.evaluate(0.0);
    let camera = scene.camera(&evaluated);
    assert_eq!(
        Outline::of(&scene, &evaluated, camera, point),
        Some(Outline::Point {
            center: DVec2::new(960.0, 540.0),
            radius: 8.0
        })
    );
    assert_eq!(Outline::of(&scene, &evaluated, camera, hidden), None);
    assert_eq!(
        Outline::of(&scene, &evaluated, camera, segment),
        Some(Outline::Line {
            line: Line::Segment {
                start: DVec2::new(960.0, 540.0),
                end: DVec2::new(1230.0, 540.0)
            },
            width: 4.0
        })
    );
    assert_eq!(Outline::of(&scene, &evaluated, camera, number), None);
}

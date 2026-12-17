use super::*;
use zl_scene::{CurveShape, DVec3, Expr, Value};

#[test]
fn a_segment_on_screen_goes_from_start_to_end() {
    let value = ObjectValue::Segment {
        start: DVec3::ZERO,
        end: DVec3::new(2.0, 0.0, 0.0),
    };
    let canvas = Scene::new().canvas();
    assert_eq!(
        Line::of(&value, Camera::default(), &canvas),
        Some(Line::Segment {
            start: DVec2::new(960.0, 540.0),
            end: DVec2::new(1230.0, 540.0)
        })
    );
}

#[test]
fn a_circle_on_screen_has_its_center_and_radius_in_pixels() {
    let value = ObjectValue::Circle {
        center: DVec3::ZERO,
        radius: 1.0,
    };
    let canvas = Scene::new().canvas();
    assert_eq!(
        Line::of(&value, Camera::default(), &canvas),
        Some(Line::Circle {
            center: DVec2::new(960.0, 540.0),
            radius: 135.0
        })
    );
}

#[test]
fn only_segments_and_circles_are_lines() {
    let canvas = Scene::new().canvas();
    let others = [
        ObjectValue::Number(Value::Real(1.0)),
        ObjectValue::Point(DVec3::ZERO),
        ObjectValue::Curve(CurveShape {
            from: 0.0,
            to: 1.0,
            variable: "t".to_string(),
            position: Expr::Variable("t".to_string()),
        }),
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

#[test]
fn a_drawn_curve_is_outlined_by_its_drawn_pieces() {
    use zl_scene::{Construction, Object, ObjectStyle, Origin};
    let graph = |width: f64| Object {
        name: "f".to_string(),
        origin: Origin::Mouse,
        construction: Construction::Graph {
            variable: "x".to_string(),
            expression: Expr::Variable("x".to_string()),
            from: Expr::Constant(Value::Real(-2.0)),
            to: Expr::Constant(Value::Real(2.0)),
        },
        style: ObjectStyle {
            width,
            ..ObjectStyle::default()
        },
    };
    let mut scene = Scene::new();
    let drawn = scene.add(graph(4.0));
    let hidden = scene.add(graph(0.0));
    let evaluated = scene.evaluate(0.0);
    let camera = scene.camera(&evaluated);
    let Some(Outline::Curve { pieces, width }) = Outline::of(&scene, &evaluated, camera, drawn)
    else {
        panic!("a drawn graph has a curve outline");
    };
    assert_eq!(width, 4.0);
    assert_eq!(pieces.len(), 1);
    assert_eq!(pieces[0].first(), Some(&DVec2::new(690.0, 810.0)));
    assert_eq!(pieces[0].last(), Some(&DVec2::new(1230.0, 270.0)));
    assert_eq!(Outline::of(&scene, &evaluated, camera, hidden), None);
}

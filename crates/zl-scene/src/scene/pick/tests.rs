use super::*;
use crate::{Command, Construction, Expr, Object, ObjectStyle, Origin, Value};
use glam::DVec3;
use std::f64::consts::{FRAC_PI_2, PI};
use zl_primitives::Color;

fn object(construction: Construction) -> Object {
    Object {
        name: "P".to_string(),
        origin: Origin::Mouse,
        construction,
        style: ObjectStyle::default(),
    }
}

fn vector(x: f64, y: f64) -> Expr {
    Expr::Constant(Value::Vector(DVec3::new(x, y, 0.0)))
}

fn point(x: f64, y: f64) -> Object {
    object(Construction::Point {
        position: vector(x, y),
    })
}

fn nearest(scene: &Scene, x: f64, y: f64, tolerance: f64) -> Option<ObjectId> {
    let evaluated = scene.evaluate(0.0);
    scene.nearest_point(&evaluated, DVec2::new(x, y), tolerance)
}

#[test]
fn a_point_is_found_up_to_the_tolerance_beyond_its_edge() {
    let mut scene = Scene::new();
    let a = scene.add(point(0.0, 0.0));
    assert_eq!(nearest(&scene, 960.0, 540.0, 10.0), Some(a));
    assert_eq!(nearest(&scene, 978.0, 540.0, 10.0), Some(a));
    assert_eq!(nearest(&scene, 978.1, 540.0, 10.0), None);
}

#[test]
fn a_bigger_point_is_found_further_away() {
    let mut scene = Scene::new();
    let mut big = point(0.0, 0.0);
    big.style.point_radius = 30.0;
    let a = scene.add(big);
    assert_eq!(nearest(&scene, 1000.0, 540.0, 10.0), Some(a));
    assert_eq!(nearest(&scene, 1000.1, 540.0, 10.0), None);
}

#[test]
fn the_nearest_point_wins() {
    let mut scene = Scene::new();
    scene.add(point(0.0, 0.0));
    let b = scene.add(point(0.2, 0.0));
    assert_eq!(nearest(&scene, 980.0, 540.0, 20.0), Some(b));
}

#[test]
fn between_equally_near_points_the_highest_in_the_draw_order_wins() {
    let mut scene = Scene::new();
    let a = scene.add(point(0.0, 0.0));
    let b = scene.add(point(0.0, 0.0));
    assert_eq!(nearest(&scene, 960.0, 540.0, 10.0), Some(b));
    scene
        .apply(Command::MoveObject { id: a, index: 1 })
        .unwrap();
    assert_eq!(nearest(&scene, 960.0, 540.0, 10.0), Some(a));
}

#[test]
fn only_defined_points_can_be_found() {
    let mut scene = Scene::new();
    scene.add(object(Construction::Point {
        position: Expr::Constant(Value::Real(1.0)),
    }));
    scene.add(object(Construction::Segment {
        start: vector(0.0, 0.0),
        end: vector(1.0, 0.0),
    }));
    scene.add(object(Construction::Circle {
        center: vector(0.0, 0.0),
        radius: Expr::Constant(Value::Real(1.0)),
    }));
    assert_eq!(nearest(&scene, 960.0, 540.0, 10.0), None);
}

#[test]
fn points_are_found_where_the_active_camera_shows_them() {
    let mut scene = Scene::new();
    let a = scene.add(point(1.0, 0.0));
    let camera = scene.add(object(Construction::Camera {
        center: vector(1.0, 0.0),
        extent: Expr::Constant(Value::Real(4.0)),
    }));
    scene.set_active_camera(Some(camera));
    assert_eq!(nearest(&scene, 960.0, 540.0, 10.0), Some(a));
    assert_eq!(nearest(&scene, 1095.0, 540.0, 10.0), None);
}

#[test]
fn an_unusable_tolerance_finds_nothing() {
    let mut scene = Scene::new();
    scene.add(point(0.0, 0.0));
    assert_eq!(nearest(&scene, 960.0, 540.0, f64::NAN), None);
    assert_eq!(nearest(&scene, 960.0, 540.0, -1.0), None);
}

#[test]
fn a_point_on_an_object_can_be_targeted() {
    let mut scene = Scene::new();
    let segment = scene.add(object(Construction::Segment {
        start: vector(0.0, 0.0),
        end: vector(2.0, 0.0),
    }));
    let p = scene.add(object(Construction::PointOn {
        object: segment,
        parameter: Expr::Constant(Value::Real(0.5)),
    }));
    assert_eq!(nearest(&scene, 1095.0, 540.0, 10.0), Some(p));
}

fn styled(construction: Construction, style: ObjectStyle) -> Object {
    Object {
        style,
        ..object(construction)
    }
}

fn line(scene: &Scene, x: f64, y: f64, tolerance: f64) -> Option<(ObjectId, f64)> {
    let evaluated = scene.evaluate(0.0);
    scene.nearest_line(&evaluated, DVec2::new(x, y), tolerance)
}

fn segment(start: (f64, f64), end: (f64, f64)) -> Construction {
    Construction::Segment {
        start: vector(start.0, start.1),
        end: vector(end.0, end.1),
    }
}

fn circle(radius: f64) -> Construction {
    Construction::Circle {
        center: vector(0.0, 0.0),
        radius: Expr::Constant(Value::Real(radius)),
    }
}

#[test]
fn a_point_that_is_not_drawn_cannot_be_targeted() {
    for radius in [0.0, f64::NAN, 1e300] {
        let mut scene = Scene::new();
        let mut hidden = point(0.0, 0.0);
        hidden.style.point_radius = radius;
        scene.add(hidden);
        assert_eq!(nearest(&scene, 960.0, 540.0, 10.0), None, "{radius}");
    }
}

#[test]
fn a_segment_is_found_up_to_the_tolerance_beyond_its_stroke() {
    let mut scene = Scene::new();
    let s = scene.add(object(segment((0.0, 0.0), (2.0, 0.0))));
    assert_eq!(line(&scene, 1095.0, 552.0, 10.0), Some((s, 0.5)));
    assert_eq!(line(&scene, 1095.0, 552.1, 10.0), None);
}

#[test]
fn beyond_its_ends_a_segment_is_reached_at_the_nearest_end() {
    let mut scene = Scene::new();
    let s = scene.add(object(segment((0.0, 0.0), (2.0, 0.0))));
    assert_eq!(line(&scene, 1235.0, 540.0, 10.0), Some((s, 1.0)));
    assert_eq!(line(&scene, 955.0, 540.0, 10.0), Some((s, 0.0)));
}

#[test]
fn a_circle_is_found_by_its_outline_with_its_angle() {
    let mut scene = Scene::new();
    let c = scene.add(object(circle(1.0)));
    assert_eq!(line(&scene, 1100.0, 540.0, 10.0), Some((c, 0.0)));
    assert_eq!(line(&scene, 1107.1, 540.0, 10.0), None);
    let (_, up) = line(&scene, 960.0, 405.0, 10.0).unwrap();
    assert!((up - FRAC_PI_2).abs() < 1e-12, "{up}");
    let (_, left) = line(&scene, 825.0, 540.0, 10.0).unwrap();
    assert!((left - PI).abs() < 1e-12, "{left}");
    assert_eq!(line(&scene, 960.0, 540.0, 10.0), None);
}

#[test]
fn only_drawn_lines_can_be_targeted() {
    let red = Color {
        r: 255,
        g: 0,
        b: 0,
        a: 255,
    };
    let no_stroke = ObjectStyle {
        width: 0.0,
        ..ObjectStyle::default()
    };
    let filled_only = ObjectStyle {
        fill: Some(red),
        ..no_stroke
    };
    let mut scene = Scene::new();
    scene.add(styled(segment((0.0, 0.0), (2.0, 0.0)), no_stroke));
    scene.add(styled(circle(1.0), no_stroke));
    assert_eq!(line(&scene, 1095.0, 540.0, 10.0), None);
    let disc = scene.add(styled(circle(1.0), filled_only));
    assert_eq!(line(&scene, 1095.0, 540.0, 10.0), Some((disc, 0.0)));
}

#[test]
fn between_equally_near_lines_the_highest_in_the_draw_order_wins() {
    let mut scene = Scene::new();
    let first = scene.add(object(segment((0.0, 0.0), (2.0, 0.0))));
    let second = scene.add(object(segment((0.0, 0.0), (2.0, 0.0))));
    assert_eq!(line(&scene, 1095.0, 540.0, 10.0), Some((second, 0.5)));
    scene
        .apply(Command::MoveObject {
            id: first,
            index: 1,
        })
        .unwrap();
    assert_eq!(line(&scene, 1095.0, 540.0, 10.0), Some((first, 0.5)));
}

#[test]
fn points_and_curves_are_not_lines_to_target() {
    let mut scene = Scene::new();
    scene.add(point(0.0, 0.0));
    scene.add(object(Construction::Graph {
        variable: "x".to_string(),
        expression: Expr::Variable("x".to_string()),
        from: Expr::Constant(Value::Real(-1.0)),
        to: Expr::Constant(Value::Real(1.0)),
    }));
    assert_eq!(line(&scene, 960.0, 540.0, 10.0), None);
}

#[test]
fn the_selectable_objects_are_the_drawn_points_and_lines_in_draw_order() {
    let mut scene = Scene::new();
    let a = scene.add(point(0.0, 0.0));
    let s = scene.add(object(segment((0.0, 0.0), (2.0, 0.0))));
    let c = scene.add(object(circle(1.0)));
    let mut hidden = point(1.0, 1.0);
    hidden.style.point_radius = 0.0;
    let hidden = scene.add(hidden);
    let number = scene.add(object(Construction::Number {
        value: Expr::Constant(Value::Real(1.0)),
    }));
    let evaluated = scene.evaluate(0.0);
    assert_eq!(scene.selectable(&evaluated), vec![s, c, a]);
    assert!(!scene.is_selectable(&evaluated, hidden));
    assert!(!scene.is_selectable(&evaluated, number));
    assert!(!scene.is_selectable(&evaluated, ObjectId(99)));
}

fn under(scene: &Scene, x: f64, y: f64) -> Vec<ObjectId> {
    let evaluated = scene.evaluate(0.0);
    scene.objects_at(&evaluated, DVec2::new(x, y), 10.0)
}

#[test]
fn the_objects_under_the_pointer_come_points_first() {
    let mut scene = Scene::new();
    let through = scene.add(object(Construction::Circle {
        center: vector(-1.0, 0.0),
        radius: Expr::Constant(Value::Real(1.0)),
    }));
    let a = scene.add(point(0.0, 0.0));
    let across = scene.add(object(segment((0.0, -1.0), (0.0, 1.0))));
    assert_eq!(under(&scene, 960.0, 540.0), vec![a, across, through]);
    assert_eq!(under(&scene, 960.0, 440.0), vec![across]);
    assert_eq!(under(&scene, 1500.0, 900.0), Vec::<ObjectId>::new());
}

#[test]
fn among_objects_of_one_kind_the_nearest_then_the_highest_comes_first() {
    let mut scene = Scene::new();
    let low = scene.add(point(0.0, 0.0));
    let high = scene.add(point(0.0, 0.0));
    let near = scene.add(point(0.05, 0.0));
    assert_eq!(under(&scene, 967.0, 540.0), vec![near, high, low]);
}

#[test]
fn the_first_object_under_the_pointer_is_the_one_found_by_the_nearest_searches() {
    let mut scene = Scene::new();
    scene.add(point(0.0, 0.0));
    scene.add(point(0.03, 0.0));
    let evaluated = scene.evaluate(0.0);
    let pixel = DVec2::new(962.0, 540.0);
    assert_eq!(
        scene.objects_at(&evaluated, pixel, 10.0).first().copied(),
        scene.nearest_point(&evaluated, pixel, 10.0)
    );
}

fn inside(scene: &Scene, corner: (f64, f64), opposite: (f64, f64)) -> Vec<ObjectId> {
    let evaluated = scene.evaluate(0.0);
    scene.objects_in(
        &evaluated,
        DVec2::new(corner.0, corner.1),
        DVec2::new(opposite.0, opposite.1),
    )
}

#[test]
fn a_rectangle_takes_the_points_whose_center_is_inside() {
    let mut scene = Scene::new();
    let a = scene.add(point(0.0, 0.0));
    scene.add(point(2.0, 0.0));
    assert_eq!(inside(&scene, (900.0, 500.0), (1000.0, 600.0)), vec![a]);
    assert_eq!(inside(&scene, (1000.0, 600.0), (900.0, 500.0)), vec![a]);
    assert_eq!(
        inside(&scene, (965.0, 545.0), (1000.0, 600.0)),
        Vec::<ObjectId>::new()
    );
}

#[test]
fn a_rectangle_takes_the_segments_it_touches() {
    let mut scene = Scene::new();
    let s = scene.add(object(segment((-1.0, 0.0), (1.0, 0.0))));
    assert_eq!(inside(&scene, (950.0, 500.0), (970.0, 580.0)), vec![s]);
    assert_eq!(
        inside(&scene, (950.0, 500.0), (970.0, 530.0)),
        Vec::<ObjectId>::new()
    );
}

#[test]
fn a_rectangle_takes_a_circle_when_it_touches_its_outline() {
    let mut scene = Scene::new();
    let c = scene.add(object(circle(1.0)));
    assert_eq!(inside(&scene, (1080.0, 520.0), (1120.0, 560.0)), vec![c]);
    assert_eq!(inside(&scene, (800.0, 380.0), (1120.0, 700.0)), vec![c]);
    assert_eq!(
        inside(&scene, (950.0, 530.0), (970.0, 550.0)),
        Vec::<ObjectId>::new()
    );
}

#[test]
fn a_rectangle_inside_a_filled_disc_takes_it() {
    let red = Color {
        r: 255,
        g: 0,
        b: 0,
        a: 255,
    };
    let mut scene = Scene::new();
    let disc = scene.add(styled(
        circle(1.0),
        ObjectStyle {
            fill: Some(red),
            ..ObjectStyle::default()
        },
    ));
    assert_eq!(inside(&scene, (950.0, 530.0), (970.0, 550.0)), vec![disc]);
}

#[test]
fn a_rectangle_takes_only_drawn_objects() {
    let mut scene = Scene::new();
    let mut hidden = point(0.0, 0.0);
    hidden.style.point_radius = 0.0;
    scene.add(hidden);
    scene.add(styled(
        segment((-1.0, 0.0), (1.0, 0.0)),
        ObjectStyle {
            width: 0.0,
            ..ObjectStyle::default()
        },
    ));
    scene.add(object(Construction::Number {
        value: Expr::Constant(Value::Real(1.0)),
    }));
    assert_eq!(
        inside(&scene, (800.0, 400.0), (1100.0, 700.0)),
        Vec::<ObjectId>::new()
    );
}

#[test]
fn the_pointer_is_projected_on_a_given_object() {
    let mut scene = Scene::new();
    let s = scene.add(object(segment((0.0, 0.0), (2.0, 0.0))));
    let c = scene.add(object(circle(1.0)));
    let p = scene.add(point(0.0, 0.0));
    let evaluated = scene.evaluate(0.0);
    let on = |id: ObjectId, x: f64, y: f64| scene.project_on(&evaluated, id, DVec2::new(x, y));
    assert_eq!(on(s, 1095.0, 900.0), Some(0.5));
    assert_eq!(on(s, 2000.0, 540.0), Some(1.0));
    let up = on(c, 960.0, 100.0).unwrap();
    assert!((up - FRAC_PI_2).abs() < 1e-12, "{up}");
    assert_eq!(on(p, 960.0, 540.0), None);
    assert_eq!(on(ObjectId(99), 960.0, 540.0), None);
}

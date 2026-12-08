use super::*;
use crate::{Command, Construction, Expr, Object, ObjectStyle, Origin, Value};
use glam::DVec3;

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

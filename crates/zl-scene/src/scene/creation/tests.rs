use super::*;
use crate::{Construction, Expr, ObjectStyle, Origin, Property, Value};
use glam::DVec3;

fn object(name: &str, construction: Construction) -> Object {
    Object {
        name: name.to_string(),
        origin: Origin::Mouse,
        construction,
        style: ObjectStyle::default(),
    }
}

fn point(name: &str) -> Object {
    object(
        name,
        Construction::Point {
            position: Expr::Constant(Value::Vector(DVec3::ZERO)),
        },
    )
}

fn position(id: ObjectId) -> Expr {
    Expr::Reference {
        object: id,
        property: Property::Position,
    }
}

fn segment(name: &str, start: ObjectId, end: ObjectId) -> Object {
    object(
        name,
        Construction::Segment {
            start: position(start),
            end: position(end),
        },
    )
}

fn number(name: &str) -> Object {
    object(
        name,
        Construction::Number {
            value: Expr::Constant(Value::Real(1.0)),
        },
    )
}

fn reordered_scene() -> Scene {
    let mut scene = Scene::new();
    let o = scene.add(point("O"));
    let i = scene.add(point("I"));
    scene.add(segment("[OI]", o, i));
    scene.add(number("k"));
    scene
        .apply(Command::MoveObject { id: o, index: 3 })
        .unwrap();
    scene
}

#[test]
fn a_creation_gives_the_same_order_as_successive_adds() {
    let mut created = reordered_scene();
    let mut added = reordered_scene();
    let a = created.reserve_id().unwrap();
    let b = created.reserve_id().unwrap();
    let ab = created.reserve_id().unwrap();
    let mut creation = created.creation();
    creation.add(a, point("A"));
    creation.add(b, point("B"));
    creation.add(ab, segment("[AB]", a, b));
    created.apply(creation.finish()).unwrap();
    added.add(point("A"));
    added.add(point("B"));
    added.add(segment("[AB]", a, b));
    assert_eq!(created.order, added.order);
    assert_eq!(created, added);
    created.assert_order_matches_objects();
}

#[test]
fn new_objects_take_their_names_one_after_the_other() {
    let mut scene = Scene::new();
    scene.add(point("A"));
    let mut creation = scene.creation();
    assert_eq!(creation.free_point_name(), "B");
    creation.add(ObjectId(1), point("B"));
    assert_eq!(creation.free_point_name(), "C");
    assert_eq!(creation.free_segment_name("A", "B"), "[AB]");
    assert_eq!(creation.free_circle_name(), "c1");
}

#[test]
fn a_segment_between_points_named_by_words_is_numbered() {
    let mut scene = Scene::new();
    scene.add(point("target"));
    scene.add(point("nucleus"));
    let mut creation = scene.creation();
    assert_eq!(creation.free_segment_name("target", "nucleus"), "s1");
    assert_eq!(creation.free_segment_name("x axis", "A"), "s1");
    creation.add(ObjectId(2), point("s1"));
    assert_eq!(creation.free_segment_name("target", "A"), "s2");
}

#[test]
fn a_creation_is_undone_at_once() {
    let mut scene = reordered_scene();
    let before = scene.clone();
    let a = scene.reserve_id().unwrap();
    let b = scene.reserve_id().unwrap();
    let mut creation = scene.creation();
    creation.add(a, point("A"));
    creation.add(b, point("B"));
    let inverse = scene.apply(creation.finish()).unwrap();
    scene.apply(inverse).unwrap();
    assert_eq!(scene.get(a), None);
    assert_eq!(scene.get(b), None);
    assert_eq!(scene.order, before.order);
}

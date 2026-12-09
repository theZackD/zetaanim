use super::*;
use std::collections::BTreeSet;
use zl_scene::{Construction, DVec3, Expr, Object, ObjectStyle, Origin, Scene, Value};

fn point(x: f64) -> Object {
    Object {
        name: "P".to_string(),
        origin: Origin::Mouse,
        construction: Construction::Point {
            position: Expr::Constant(Value::Vector(DVec3::new(x, 0.0, 0.0))),
        },
        style: ObjectStyle::default(),
    }
}

fn document_with_points() -> (Document, ObjectId, ObjectId) {
    let mut scene = Scene::new();
    let a = scene.add(point(0.0));
    let b = scene.add(point(1.0));
    (Document::new(scene, None), a, b)
}

fn selected(document: &Document) -> BTreeSet<ObjectId> {
    document.selection().clone()
}

#[test]
fn a_click_on_an_object_selects_only_it() {
    let (mut document, a, b) = document_with_points();
    apply(
        &mut document,
        Click {
            target: Some(a),
            shift: false,
        },
    );
    apply(
        &mut document,
        Click {
            target: Some(b),
            shift: false,
        },
    );
    assert_eq!(selected(&document), BTreeSet::from([b]));
}

#[test]
fn shift_click_adds_or_removes_an_object() {
    let (mut document, a, b) = document_with_points();
    apply(
        &mut document,
        Click {
            target: Some(a),
            shift: false,
        },
    );
    apply(
        &mut document,
        Click {
            target: Some(b),
            shift: true,
        },
    );
    assert_eq!(selected(&document), BTreeSet::from([a, b]));
    apply(
        &mut document,
        Click {
            target: Some(a),
            shift: true,
        },
    );
    assert_eq!(selected(&document), BTreeSet::from([b]));
}

#[test]
fn a_click_in_the_void_clears_the_selection_unless_shift_is_held() {
    let (mut document, a, _) = document_with_points();
    apply(
        &mut document,
        Click {
            target: Some(a),
            shift: false,
        },
    );
    apply(
        &mut document,
        Click {
            target: None,
            shift: true,
        },
    );
    assert_eq!(selected(&document), BTreeSet::from([a]));
    apply(
        &mut document,
        Click {
            target: None,
            shift: false,
        },
    );
    assert!(document.selection().is_empty());
}

#[test]
fn clicking_again_on_the_selected_object_takes_the_one_below() {
    let (a, c1, c2) = (ObjectId(0), ObjectId(1), ObjectId(2));
    let candidates = [a, c1, c2];
    assert_eq!(chosen(&BTreeSet::new(), &candidates, false), Some(a));
    assert_eq!(chosen(&BTreeSet::from([a]), &candidates, false), Some(c1));
    assert_eq!(chosen(&BTreeSet::from([c1]), &candidates, false), Some(c2));
    assert_eq!(chosen(&BTreeSet::from([c2]), &candidates, false), Some(a));
}

#[test]
fn the_first_object_is_taken_otherwise() {
    let (a, c1, other) = (ObjectId(0), ObjectId(1), ObjectId(9));
    let candidates = [a, c1];
    assert_eq!(
        chosen(&BTreeSet::from([other]), &candidates, false),
        Some(a)
    );
    assert_eq!(
        chosen(&BTreeSet::from([a, other]), &candidates, false),
        Some(a)
    );
    assert_eq!(chosen(&BTreeSet::from([a]), &candidates, true), Some(a));
    assert_eq!(chosen(&BTreeSet::from([a]), &[], false), None);
    assert_eq!(chosen(&BTreeSet::from([a]), &[a], false), Some(a));
}

#[test]
fn a_right_click_selects_only_an_unselected_object() {
    let (mut document, a, b) = document_with_points();
    document.select_only(a);
    select_for_menu(&mut document, &[b]);
    assert_eq!(selected(&document), BTreeSet::from([b]));
}

#[test]
fn a_right_click_on_the_selection_keeps_it_whole() {
    let (mut document, a, b) = document_with_points();
    document.select_many(vec![a, b], false);
    select_for_menu(&mut document, &[b, a]);
    assert_eq!(selected(&document), BTreeSet::from([a, b]));
}

#[test]
fn a_right_click_in_the_void_clears_the_selection() {
    let (mut document, a, _) = document_with_points();
    document.select_only(a);
    select_for_menu(&mut document, &[]);
    assert!(document.selection().is_empty());
}

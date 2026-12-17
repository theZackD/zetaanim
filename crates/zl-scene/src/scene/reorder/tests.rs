use super::*;
use crate::{Construction, Expr, Object, ObjectStyle, Origin, Value};
use glam::DVec3;

fn point(name: &str) -> Object {
    Object {
        name: name.to_string(),
        origin: Origin::Mouse,
        construction: Construction::Point {
            position: Expr::Constant(Value::Vector(DVec3::ZERO)),
        },
        style: ObjectStyle::default(),
    }
}

fn number(name: &str) -> Object {
    Object {
        name: name.to_string(),
        origin: Origin::Mouse,
        construction: Construction::Number {
            value: Expr::Constant(Value::Real(1.0)),
        },
        style: ObjectStyle::default(),
    }
}

fn four_points() -> (Scene, [ObjectId; 4]) {
    let mut scene = Scene::new();
    let a = scene.add(point("A"));
    let b = scene.add(point("B"));
    let c = scene.add(point("C"));
    let d = scene.add(point("D"));
    (scene, [a, b, c, d])
}

fn after(scene: &Scene, ids: &[ObjectId], action: Reorder) -> Option<Vec<ObjectId>> {
    applied(scene, scene.reorder(ids, action)?)
}

fn arranged(scene: &Scene, ids: &[ObjectId]) -> Option<Vec<ObjectId>> {
    applied(scene, scene.arrange(ids)?)
}

fn applied(scene: &Scene, command: Command) -> Option<Vec<ObjectId>> {
    let mut moved = scene.clone();
    let inverse = moved.apply(command).unwrap();
    moved.assert_order_matches_objects();
    let order = moved.order.clone();
    moved.apply(inverse).unwrap();
    assert_eq!(moved.order, scene.order, "the inverse puts the order back");
    Some(order)
}

#[test]
fn the_front_takes_the_selection_to_the_top_in_its_order() {
    let (scene, [a, b, c, d]) = four_points();
    assert_eq!(after(&scene, &[b], Reorder::Front), Some(vec![a, c, d, b]));
    assert_eq!(
        after(&scene, &[c, a], Reorder::Front),
        Some(vec![b, d, a, c])
    );
    assert_eq!(after(&scene, &[d], Reorder::Front), None);
}

#[test]
fn the_back_takes_the_selection_to_the_bottom_in_its_order() {
    let (scene, [a, b, c, d]) = four_points();
    assert_eq!(after(&scene, &[c], Reorder::Back), Some(vec![c, a, b, d]));
    assert_eq!(
        after(&scene, &[d, b], Reorder::Back),
        Some(vec![b, d, a, c])
    );
    assert_eq!(after(&scene, &[a], Reorder::Back), None);
}

#[test]
fn forward_moves_each_selected_object_above_the_next_one() {
    let (scene, [a, b, c, d]) = four_points();
    assert_eq!(
        after(&scene, &[b], Reorder::Forward),
        Some(vec![a, c, b, d])
    );
    assert_eq!(
        after(&scene, &[a, b], Reorder::Forward),
        Some(vec![c, a, b, d])
    );
    assert_eq!(
        after(&scene, &[a, c], Reorder::Forward),
        Some(vec![b, a, d, c])
    );
    assert_eq!(after(&scene, &[d], Reorder::Forward), None);
}

#[test]
fn backward_moves_each_selected_object_below_the_previous_one() {
    let (scene, [a, b, c, d]) = four_points();
    assert_eq!(
        after(&scene, &[c], Reorder::Backward),
        Some(vec![a, c, b, d])
    );
    assert_eq!(
        after(&scene, &[c, d], Reorder::Backward),
        Some(vec![a, c, d, b])
    );
    assert_eq!(
        after(&scene, &[b, d], Reorder::Backward),
        Some(vec![b, a, d, c])
    );
    assert_eq!(after(&scene, &[a], Reorder::Backward), None);
}

#[test]
fn forward_and_backward_skip_the_objects_that_are_never_drawn() {
    let mut scene = Scene::new();
    let a = scene.add(point("A"));
    let b = scene.add(point("B"));
    let hidden = scene.add(number("k"));
    scene
        .apply(Command::MoveObject {
            id: hidden,
            index: 1,
        })
        .unwrap();
    assert_eq!(scene.order, vec![a, hidden, b]);
    assert_eq!(
        after(&scene, &[a], Reorder::Forward),
        Some(vec![hidden, b, a])
    );
    assert_eq!(
        after(&scene, &[b], Reorder::Backward),
        Some(vec![b, a, hidden])
    );
}

#[test]
fn an_empty_or_unknown_selection_changes_nothing() {
    let (scene, _) = four_points();
    assert_eq!(scene.reorder(&[], Reorder::Front), None);
    assert_eq!(scene.reorder(&[ObjectId(99)], Reorder::Forward), None);
}

#[test]
fn arranged_objects_swap_the_places_they_hold() {
    let (scene, [a, b, c, d]) = four_points();
    assert_eq!(arranged(&scene, &[d, c, b, a]), Some(vec![d, c, b, a]));
    assert_eq!(arranged(&scene, &[c, a]), Some(vec![c, b, a, d]));
    assert_eq!(arranged(&scene, &[a, c]), None);
    assert_eq!(arranged(&scene, &[]), None);
}

#[test]
fn arranging_figures_leaves_hidden_objects_where_they_are() {
    let mut scene = Scene::new();
    let a = scene.add(point("A"));
    let b = scene.add(point("B"));
    let n = scene.add(number("n"));
    let forward = scene.reorder(&[n], Reorder::Forward).unwrap();
    scene.apply(forward).unwrap();
    assert_eq!(scene.order, vec![a, n, b]);
    assert_eq!(arranged(&scene, &[b, a]), Some(vec![b, n, a]));
}

#[test]
fn arranging_unknown_or_repeated_objects_changes_nothing() {
    let (scene, [a, b, _, _]) = four_points();
    assert_eq!(arranged(&scene, &[b, ObjectId(99)]), None);
    assert_eq!(arranged(&scene, &[b, a, b]), None);
}

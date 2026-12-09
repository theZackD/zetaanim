use super::*;
use crate::{
    Animation, Construction, Easing, Expr, History, Object, ObjectStyle, Origin, Property, Value,
};

fn number(name: &str, value: f64) -> Object {
    with_value(name, Expr::Constant(Value::Real(value)))
}

fn copy_of(name: &str, id: ObjectId) -> Object {
    let reference = Expr::Reference {
        object: id,
        property: Property::Value,
    };
    with_value(name, reference)
}

fn with_value(name: &str, value: Expr) -> Object {
    Object {
        name: name.to_string(),
        origin: Origin::Mouse,
        construction: Construction::Number { value },
        style: ObjectStyle::default(),
    }
}

fn animation(object: ObjectId, to: f64) -> Animation {
    Animation {
        object,
        property: Property::Value,
        to: Value::Real(to),
        duration: 1.0,
        delay: 0.0,
        easing: Easing::Linear,
    }
}

fn step(animations: Vec<Animation>, pause: f64) -> Step {
    Step { animations, pause }
}

fn delete(history: &mut History, roots: &[ObjectId]) {
    let command = history.scene().deletion(roots).unwrap();
    history
        .execute(command)
        .expect("a deletion must be accepted");
    history.scene().assert_order_matches_objects();
}

#[test]
fn deleting_an_object_also_deletes_what_depends_on_it() {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    let b = scene.add(copy_of("b", a));
    let c = scene.add(copy_of("c", b));
    let d = scene.add(number("d", 4.0));
    let mut history = History::new(scene);
    delete(&mut history, &[a]);
    let scene = history.scene();
    assert_eq!(scene.get(a), None);
    assert_eq!(scene.get(b), None);
    assert_eq!(scene.get(c), None);
    assert_eq!(scene.get(d), Some(&number("d", 4.0)));
}

#[test]
fn deleting_keeps_what_the_object_depends_on() {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    let b = scene.add(copy_of("b", a));
    let c = scene.add(copy_of("c", b));
    let mut history = History::new(scene);
    delete(&mut history, &[b]);
    let scene = history.scene();
    assert_eq!(scene.get(a), Some(&number("a", 1.0)));
    assert_eq!(scene.get(b), None);
    assert_eq!(scene.get(c), None);
}

#[test]
fn animations_on_deleted_objects_go_and_the_others_keep_their_order() {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    let b = scene.add(number("b", 2.0));
    let c = scene.add(number("c", 3.0));
    scene.add_step(step(
        vec![animation(a, 5.0), animation(b, 6.0), animation(c, 7.0)],
        0.5,
    ));
    let mut history = History::new(scene);
    delete(&mut history, &[b]);
    assert_eq!(
        history.scene().timeline().steps,
        vec![step(vec![animation(a, 5.0), animation(c, 7.0)], 0.5)]
    );
}

#[test]
fn a_step_that_loses_all_its_animations_disappears_but_a_wait_stays() {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    let b = scene.add(number("b", 2.0));
    scene.add_step(step(vec![animation(a, 5.0)], 1.0));
    scene.add_step(step(Vec::new(), 2.0));
    scene.add_step(step(vec![animation(a, 6.0)], 3.0));
    scene.add_step(step(vec![animation(b, 7.0)], 4.0));
    let mut history = History::new(scene);
    delete(&mut history, &[a]);
    assert_eq!(
        history.scene().timeline().steps,
        vec![step(Vec::new(), 2.0), step(vec![animation(b, 7.0)], 4.0)]
    );
}

#[test]
fn deleting_the_active_camera_clears_it() {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    scene.set_active_camera(Some(a));
    let mut history = History::new(scene);
    delete(&mut history, &[a]);
    assert_eq!(history.scene().active_camera(), None);
}

#[test]
fn undoing_a_deletion_puts_everything_back_in_place() {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    let b = scene.add(copy_of("b", a));
    let c = scene.add(number("c", 3.0));
    scene.add_step(step(vec![animation(c, 5.0), animation(b, 6.0)], 0.5));
    scene.add_step(step(vec![animation(a, 7.0)], 1.0));
    scene.add_step(step(Vec::new(), 2.0));
    scene.add_step(step(vec![animation(b, 8.0), animation(c, 9.0)], 3.0));
    scene.set_active_camera(Some(b));
    let before = scene.clone();
    let mut history = History::new(scene);
    delete(&mut history, &[a]);
    let after = history.scene().clone();
    assert!(history.undo());
    assert_eq!(*history.scene(), before);
    assert!(history.redo());
    assert_eq!(*history.scene(), after);
}

#[test]
fn undoing_a_deletion_puts_interleaved_objects_back_in_order() {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    let b = scene.add(copy_of("b", a));
    let x = scene.add(number("x", 3.0));
    let y = scene.add(number("y", 4.0));
    scene
        .apply(Command::MoveObject { id: x, index: 1 })
        .unwrap();
    scene
        .apply(Command::MoveObject { id: y, index: 0 })
        .unwrap();
    assert_eq!(scene.order, vec![y, a, x, b]);
    let before = scene.clone();
    let mut history = History::new(scene);
    delete(&mut history, &[a]);
    assert_eq!(history.scene().order, vec![y, x]);
    assert!(history.undo());
    assert_eq!(*history.scene(), before);
    history.scene().assert_order_matches_objects();
}

#[test]
fn deleting_an_object_and_one_of_its_dependents_at_once() {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    let b = scene.add(copy_of("b", a));
    let mut history = History::new(scene);
    delete(&mut history, &[a, b]);
    assert_eq!(history.scene().get(a), None);
    assert_eq!(history.scene().get(b), None);
}

#[test]
fn deleting_an_object_caught_in_a_cycle_from_a_file() {
    let mut scene = Scene::new();
    let a = scene.add(copy_of("a", ObjectId(1)));
    let b = scene.add(copy_of("b", a));
    let c = scene.add(copy_of("c", a));
    let mut history = History::new(scene);
    delete(&mut history, &[a]);
    assert_eq!(history.scene().get(a), None);
    assert_eq!(history.scene().get(b), None);
    assert_eq!(history.scene().get(c), None);
}

#[test]
fn deleting_an_unknown_object_is_refused() {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    assert_eq!(
        scene.deletion(&[a, ObjectId(7)]),
        Err(CommandError::UnknownObject(ObjectId(7)))
    );
}

#[test]
fn deleting_an_object_deletes_the_points_on_it() {
    let at = |x: f64| Expr::Constant(Value::Vector(glam::DVec3::new(x, 0.0, 0.0)));
    let mut scene = Scene::new();
    let segment = scene.add(Object {
        name: "[AB]".to_string(),
        origin: Origin::Mouse,
        construction: Construction::Segment {
            start: at(0.0),
            end: at(1.0),
        },
        style: ObjectStyle::default(),
    });
    let p = scene.add(Object {
        name: "P".to_string(),
        origin: Origin::Mouse,
        construction: Construction::PointOn {
            object: segment,
            parameter: Expr::Constant(Value::Real(0.5)),
        },
        style: ObjectStyle::default(),
    });
    let deletion = scene.deletion(&[segment]).unwrap();
    scene.apply(deletion).unwrap();
    assert_eq!(scene.get(segment), None);
    assert_eq!(scene.get(p), None);
}

#[test]
fn an_object_comes_with_all_that_depends_on_it() {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    let b = scene.add(copy_of("b", a));
    let c = scene.add(copy_of("c", b));
    let other = scene.add(number("other", 2.0));
    let removed = scene.with_dependents(&[a]).unwrap();
    assert_eq!(removed, std::collections::BTreeSet::from([a, b, c]));
    assert!(!removed.contains(&other));
}

use super::*;
use crate::{Canvas, CanvasFormat, Construction, Expr, ObjectStyle, Origin, Value};

fn number(name: &str, value: f64) -> Object {
    Object {
        name: name.to_string(),
        origin: Origin::Mouse,
        construction: Construction::Number {
            value: Expr::Constant(Value::Real(value)),
        },
        style: ObjectStyle::default(),
    }
}

fn wait(seconds: f64) -> Step {
    Step {
        animations: Vec::new(),
        pause: seconds,
    }
}

fn scene_with_steps() -> Scene {
    let mut scene = Scene::new();
    scene.add_step(wait(1.0));
    scene.add_step(wait(2.0));
    scene.add_step(wait(3.0));
    scene
}

fn assert_round_trip(scene: &mut Scene, command: Command) {
    let before = scene.clone();
    let inverse = scene.apply(command).expect("the command must apply");
    scene.assert_order_matches_objects();
    let after = scene.clone();
    let redo = scene.apply(inverse).expect("the inverse must apply");
    scene.assert_order_matches_objects();
    assert_eq!(*scene, before, "undo must give back the scene before");
    scene.apply(redo).expect("the redo must apply");
    scene.assert_order_matches_objects();
    assert_eq!(*scene, after, "redo must give back the scene after");
}

fn assert_refused(scene: &mut Scene, command: Command, error: CommandError) {
    let before = scene.clone();
    assert_eq!(scene.apply(command), Err(error));
    scene.assert_order_matches_objects();
    assert_eq!(
        *scene, before,
        "a refused command must not change the scene"
    );
}

fn scene_with_numbers() -> (Scene, [ObjectId; 3]) {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    let b = scene.add(number("b", 2.0));
    let c = scene.add(number("c", 3.0));
    (scene, [a, b, c])
}

#[test]
fn moving_an_object_can_be_undone_and_redone() {
    for index in [0, 1, 2] {
        let (mut scene, [a, _, _]) = scene_with_numbers();
        assert_round_trip(&mut scene, Command::MoveObject { id: a, index });
    }
}

#[test]
fn an_object_moves_to_its_index_in_the_list_without_it() {
    let (mut scene, [a, b, c]) = scene_with_numbers();
    scene
        .apply(Command::MoveObject { id: a, index: 2 })
        .unwrap();
    assert_eq!(scene.order, vec![b, c, a]);
    scene
        .apply(Command::MoveObject { id: c, index: 0 })
        .unwrap();
    assert_eq!(scene.order, vec![c, b, a]);
}

#[test]
fn an_object_is_inserted_at_its_index() {
    let (mut scene, [a, b, c]) = scene_with_numbers();
    let d = scene.reserve_id().unwrap();
    let command = Command::InsertObject {
        id: d,
        object: Box::new(number("d", 4.0)),
        index: 1,
    };
    scene.apply(command).unwrap();
    assert_eq!(scene.order, vec![a, d, b, c]);
}

#[test]
fn undoing_a_removal_puts_the_object_back_at_its_index() {
    let (mut scene, [a, b, c]) = scene_with_numbers();
    let inverse = scene.apply(Command::RemoveObject { id: b }).unwrap();
    assert_eq!(scene.order, vec![a, c]);
    scene.apply(inverse).unwrap();
    assert_eq!(scene.order, vec![a, b, c]);
}

#[test]
fn an_index_outside_the_list_is_refused() {
    let (mut scene, [a, _, _]) = scene_with_numbers();
    let d = scene.reserve_id().unwrap();
    let insert = Command::InsertObject {
        id: d,
        object: Box::new(number("d", 4.0)),
        index: 4,
    };
    assert_refused(&mut scene, insert, CommandError::IndexOutOfRange(4));
    let too_far = Command::MoveObject { id: a, index: 3 };
    assert_refused(&mut scene, too_far, CommandError::IndexOutOfRange(3));
    let unknown = Command::MoveObject {
        id: ObjectId(7),
        index: 0,
    };
    assert_refused(
        &mut scene,
        unknown,
        CommandError::UnknownObject(ObjectId(7)),
    );
}

#[test]
fn inserting_an_object_can_be_undone_and_redone() {
    let mut scene = Scene::new();
    scene.add(number("a", 1.0));
    let id = scene.reserve_id().unwrap();
    let command = Command::InsertObject {
        id,
        object: Box::new(number("b", 2.0)),
        index: 0,
    };
    assert_round_trip(&mut scene, command);
}

#[test]
fn removing_an_object_can_be_undone_and_redone() {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    scene.add(number("b", 2.0));
    assert_round_trip(&mut scene, Command::RemoveObject { id: a });
}

#[test]
fn undoing_a_removal_puts_the_object_back_under_its_id() {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    let inverse = scene.apply(Command::RemoveObject { id: a }).unwrap();
    assert_eq!(
        inverse,
        Command::InsertObject {
            id: a,
            object: Box::new(number("a", 1.0)),
            index: 0,
        }
    );
    scene.apply(inverse).unwrap();
    assert_eq!(scene.get(a), Some(&number("a", 1.0)));
}

#[test]
fn inserting_needs_a_reserved_id() {
    let mut scene = Scene::new();
    scene.add(number("a", 1.0));
    let command = Command::InsertObject {
        id: ObjectId(1),
        object: Box::new(number("b", 2.0)),
        index: 0,
    };
    assert_refused(
        &mut scene,
        command,
        CommandError::IdNotReserved(ObjectId(1)),
    );
}

#[test]
fn inserting_on_a_taken_id_is_refused() {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    let command = Command::InsertObject {
        id: a,
        object: Box::new(number("b", 2.0)),
        index: 0,
    };
    assert_refused(&mut scene, command, CommandError::IdTaken(a));
}

#[test]
fn a_group_can_be_undone_and_redone() {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    let b = scene.reserve_id().unwrap();
    let group = Command::Group(vec![
        Command::InsertObject {
            id: b,
            object: Box::new(number("b", 2.0)),
            index: 0,
        },
        Command::RemoveObject { id: a },
    ]);
    assert_round_trip(&mut scene, group);
}

#[test]
fn a_group_is_undone_in_reverse_order() {
    let mut scene = Scene::new();
    scene.add(number("a", 1.0));
    let b = scene.reserve_id().unwrap();
    let group = Command::Group(vec![
        Command::InsertObject {
            id: b,
            object: Box::new(number("b", 2.0)),
            index: 0,
        },
        Command::RemoveObject { id: b },
    ]);
    assert_round_trip(&mut scene, group);
}

#[test]
fn a_failing_group_changes_nothing() {
    let mut scene = Scene::new();
    scene.add(number("a", 1.0));
    let b = scene.reserve_id().unwrap();
    let group = Command::Group(vec![
        Command::InsertObject {
            id: b,
            object: Box::new(number("b", 2.0)),
            index: 0,
        },
        Command::RemoveObject { id: ObjectId(7) },
    ]);
    assert_refused(&mut scene, group, CommandError::UnknownObject(ObjectId(7)));
}

#[test]
fn a_failing_nested_group_changes_nothing() {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    let b = scene.reserve_id().unwrap();
    let insert_b = Command::InsertObject {
        id: b,
        object: Box::new(number("b", 2.0)),
        index: 0,
    };
    let group = Command::Group(vec![
        Command::RemoveObject { id: a },
        Command::Group(vec![insert_b.clone(), insert_b]),
    ]);
    assert_refused(&mut scene, group, CommandError::IdTaken(b));
}

#[test]
fn replacing_an_object_can_be_undone_and_redone() {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    let command = Command::ReplaceObject {
        id: a,
        object: Box::new(number("a", 5.0)),
    };
    assert_round_trip(&mut scene, command);
}

#[test]
fn replacing_an_unknown_object_is_refused() {
    let mut scene = Scene::new();
    scene.add(number("a", 1.0));
    let command = Command::ReplaceObject {
        id: ObjectId(7),
        object: Box::new(number("b", 2.0)),
    };
    assert_refused(
        &mut scene,
        command,
        CommandError::UnknownObject(ObjectId(7)),
    );
}

#[test]
fn changing_the_canvas_can_be_undone_and_redone() {
    let mut scene = Scene::new();
    let canvas = Canvas {
        format: CanvasFormat::Portrait,
        ..Canvas::default()
    };
    assert_round_trip(&mut scene, Command::SetCanvas(canvas));
}

#[test]
fn changing_the_active_camera_can_be_undone_and_redone() {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    assert_round_trip(&mut scene, Command::SetActiveCamera(Some(a)));
    scene.set_active_camera(Some(a));
    assert_round_trip(&mut scene, Command::SetActiveCamera(None));
}

#[test]
fn undoing_brings_back_a_camera_absent_from_the_scene() {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    scene.set_active_camera(Some(ObjectId(7)));
    assert_round_trip(&mut scene, Command::SetActiveCamera(Some(a)));
}

#[test]
fn inserting_a_step_can_be_undone_and_redone() {
    for index in [0, 1, 3] {
        let mut scene = scene_with_steps();
        let command = Command::InsertStep {
            index,
            step: wait(9.0),
        };
        assert_round_trip(&mut scene, command);
    }
}

#[test]
fn removing_a_step_can_be_undone_and_redone() {
    for index in [0, 1, 2] {
        let mut scene = scene_with_steps();
        assert_round_trip(&mut scene, Command::RemoveStep { index });
    }
}

#[test]
fn replacing_a_step_can_be_undone_and_redone() {
    let mut scene = scene_with_steps();
    let command = Command::ReplaceStep {
        index: 1,
        step: wait(9.0),
    };
    assert_round_trip(&mut scene, command);
}

#[test]
fn a_step_index_out_of_range_is_refused() {
    let mut scene = scene_with_steps();
    let insert = Command::InsertStep {
        index: 4,
        step: wait(9.0),
    };
    assert_refused(&mut scene, insert, CommandError::StepOutOfRange(4));
    let remove = Command::RemoveStep { index: 3 };
    assert_refused(&mut scene, remove, CommandError::StepOutOfRange(3));
    let replace = Command::ReplaceStep {
        index: 3,
        step: wait(9.0),
    };
    assert_refused(&mut scene, replace, CommandError::StepOutOfRange(3));
}

#[test]
fn removing_an_unknown_object_is_refused() {
    let mut scene = Scene::new();
    scene.add(number("a", 1.0));
    let command = Command::RemoveObject { id: ObjectId(7) };
    assert_refused(
        &mut scene,
        command,
        CommandError::UnknownObject(ObjectId(7)),
    );
}

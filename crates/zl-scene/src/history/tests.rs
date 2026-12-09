use super::*;
use crate::{
    Animation, Canvas, CanvasFormat, Construction, Easing, Expr, Object, ObjectStyle, Origin,
    Property, Step, Value,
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

fn insert(history: &mut History, object: Object) -> ObjectId {
    let id = history.reserve_id().unwrap();
    let index = history.scene().default_index(&object);
    let command = Command::InsertObject {
        id,
        object: Box::new(object),
        index,
    };
    history.execute(command).unwrap();
    history.scene().assert_order_matches_objects();
    id
}

fn replace(id: ObjectId, object: Object) -> Command {
    Command::ReplaceObject {
        id,
        object: Box::new(object),
    }
}

fn assert_refused(history: &mut History, command: Command, error: CommandError) {
    let scene = history.scene().clone();
    let revision = history.revision();
    assert_eq!(history.execute(command), Err(error));
    history.scene().assert_order_matches_objects();
    assert_eq!(
        *history.scene(),
        scene,
        "a refused command must not change the scene"
    );
    assert_eq!(history.revision(), revision);
}

fn canvas(format: CanvasFormat) -> Canvas {
    Canvas {
        format,
        ..Canvas::default()
    }
}

fn scene_with_a_cycle() -> Scene {
    let mut scene = Scene::new();
    scene.add(copy_of("a", ObjectId(1)));
    scene.add(copy_of("b", ObjectId(0)));
    scene
}

#[test]
fn undo_and_redo_walk_through_the_history() {
    let mut history = History::new(Scene::new());
    let id = history.reserve_id().unwrap();
    let before = history.scene().clone();
    let command = Command::InsertObject {
        id,
        object: Box::new(number("a", 1.0)),
        index: 0,
    };
    history.execute(command).unwrap();
    let after = history.scene().clone();
    assert!(history.undo());
    assert_eq!(*history.scene(), before);
    assert!(history.redo());
    assert_eq!(*history.scene(), after);
}

#[test]
fn the_history_says_what_can_be_undone_and_redone() {
    let mut history = History::new(Scene::new());
    assert!(!history.can_undo());
    assert!(!history.can_redo());
    insert(&mut history, number("a", 1.0));
    assert!(history.can_undo());
    assert!(!history.can_redo());
    history.undo();
    assert!(!history.can_undo());
    assert!(history.can_redo());
}

#[test]
fn undo_and_redo_without_history_do_nothing() {
    let mut history = History::new(Scene::new());
    assert!(!history.undo());
    assert!(!history.redo());
    assert_eq!(history.revision(), 0);
}

#[test]
fn a_new_command_clears_the_redo_stack() {
    let mut history = History::new(Scene::new());
    insert(&mut history, number("a", 1.0));
    history.undo();
    insert(&mut history, number("b", 2.0));
    assert!(!history.redo());
}

#[test]
fn the_revision_moves_with_every_change_of_the_scene() {
    let mut history = History::new(Scene::new());
    let a = history.reserve_id().unwrap();
    assert_eq!(history.revision(), 0);
    let command = Command::InsertObject {
        id: a,
        object: Box::new(number("a", 1.0)),
        index: 0,
    };
    history.execute(command).unwrap();
    assert_eq!(history.revision(), 1);
    history.undo();
    assert_eq!(history.revision(), 2);
    history.redo();
    assert_eq!(history.revision(), 3);
    let refused = Command::RemoveObject { id: ObjectId(7) };
    assert!(history.execute(refused).is_err());
    assert_eq!(history.revision(), 3);
}

#[test]
fn a_command_that_creates_a_cycle_is_refused() {
    let mut history = History::new(Scene::new());
    let a = insert(&mut history, number("a", 1.0));
    let b = insert(&mut history, copy_of("b", a));
    assert_refused(
        &mut history,
        replace(a, copy_of("a", b)),
        CommandError::Cycle(a),
    );
}

#[test]
fn an_insertion_cannot_close_a_cycle_through_an_orphan_reference() {
    let mut scene = Scene::new();
    let a = scene.add(copy_of("a", ObjectId(7)));
    let mut history = History::new(scene);
    let mut id = history.reserve_id().unwrap();
    while id != ObjectId(7) {
        id = history.reserve_id().unwrap();
    }
    let command = Command::InsertObject {
        id,
        object: Box::new(copy_of("b", a)),
        index: 0,
    };
    assert_refused(&mut history, command, CommandError::Cycle(a));
}

#[test]
fn a_reference_to_an_absent_object_is_refused() {
    let mut history = History::new(Scene::new());
    let a = insert(&mut history, number("a", 1.0));
    let command = replace(a, copy_of("a", ObjectId(42)));
    assert_refused(
        &mut history,
        command,
        CommandError::OrphanReference(ObjectId(42)),
    );
}

#[test]
fn removing_an_object_that_others_use_is_refused() {
    let mut history = History::new(Scene::new());
    let a = insert(&mut history, number("a", 1.0));
    insert(&mut history, copy_of("b", a));
    let command = Command::RemoveObject { id: a };
    assert_refused(&mut history, command, CommandError::OrphanReference(a));
}

#[test]
fn an_animation_on_an_absent_object_is_refused() {
    let mut history = History::new(Scene::new());
    let animation = Animation {
        object: ObjectId(42),
        property: Property::Value,
        to: Value::Real(1.0),
        duration: 1.0,
        delay: 0.0,
        easing: Easing::Linear,
    };
    let step = Step {
        animations: vec![animation],
        pause: 0.0,
    };
    let command = Command::InsertStep { index: 0, step };
    assert_refused(
        &mut history,
        command,
        CommandError::OrphanReference(ObjectId(42)),
    );
}

#[test]
fn the_camera_cannot_point_to_an_absent_object() {
    let mut history = History::new(Scene::new());
    let command = Command::SetActiveCamera(Some(ObjectId(42)));
    assert_refused(
        &mut history,
        command,
        CommandError::OrphanReference(ObjectId(42)),
    );
}

#[test]
fn an_orphan_reference_from_a_file_is_tolerated() {
    let mut scene = Scene::new();
    let a = scene.add(copy_of("a", ObjectId(7)));
    let mut history = History::new(scene);
    assert_eq!(
        history.execute(replace(a, copy_of("renamed", ObjectId(7)))),
        Ok(())
    );
}

#[test]
fn a_cycle_from_a_file_does_not_block_other_commands() {
    let mut history = History::new(scene_with_a_cycle());
    let id = history.reserve_id().unwrap();
    let command = Command::InsertObject {
        id,
        object: Box::new(number("c", 3.0)),
        index: 0,
    };
    assert_eq!(history.execute(command), Ok(()));
}

#[test]
fn undoing_the_repair_of_a_cycle_is_never_refused() {
    let mut history = History::new(scene_with_a_cycle());
    let before = history.scene().clone();
    assert_eq!(
        history.execute(replace(ObjectId(0), number("a", 1.0))),
        Ok(())
    );
    assert!(history.undo());
    assert_eq!(*history.scene(), before);
    assert!(history.redo());
}

#[test]
fn merged_changes_of_one_target_are_undone_at_once() {
    let mut history = History::new(Scene::new());
    let before = history.scene().clone();
    for format in [
        CanvasFormat::Portrait,
        CanvasFormat::Classic,
        CanvasFormat::Square,
    ] {
        let command = Command::SetCanvas(canvas(format));
        history.execute_merging(command).unwrap();
    }
    assert_eq!(history.revision(), 3);
    assert!(history.undo());
    assert_eq!(*history.scene(), before);
    assert!(!history.can_undo());
    assert!(history.redo());
    assert_eq!(history.scene().canvas(), canvas(CanvasFormat::Square));
}

#[test]
fn closing_the_merge_starts_a_new_undo_step() {
    let mut history = History::new(Scene::new());
    let portrait = Command::SetCanvas(canvas(CanvasFormat::Portrait));
    history.execute_merging(portrait).unwrap();
    history.close_merge();
    let square = Command::SetCanvas(canvas(CanvasFormat::Square));
    history.execute_merging(square).unwrap();
    history.undo();
    assert_eq!(history.scene().canvas(), canvas(CanvasFormat::Portrait));
    history.undo();
    assert_eq!(history.scene().canvas(), Canvas::default());
}

#[test]
fn a_plain_execution_is_never_merged() {
    let mut history = History::new(Scene::new());
    let portrait = Command::SetCanvas(canvas(CanvasFormat::Portrait));
    history.execute(portrait).unwrap();
    let square = Command::SetCanvas(canvas(CanvasFormat::Square));
    history.execute_merging(square).unwrap();
    history.undo();
    assert_eq!(history.scene().canvas(), canvas(CanvasFormat::Portrait));
}

#[test]
fn merging_never_mixes_different_targets() {
    let mut history = History::new(Scene::new());
    let a = insert(&mut history, number("a", 1.0));
    let portrait = Command::SetCanvas(canvas(CanvasFormat::Portrait));
    history.execute_merging(portrait).unwrap();
    history
        .execute_merging(replace(a, number("a", 5.0)))
        .unwrap();
    history.undo();
    assert_eq!(history.scene().get(a), Some(&number("a", 1.0)));
    assert_eq!(history.scene().canvas(), canvas(CanvasFormat::Portrait));
    history.undo();
    assert_eq!(history.scene().canvas(), Canvas::default());
}

#[test]
fn a_new_history_is_not_modified() {
    let history = History::new(Scene::new());
    assert!(!history.is_modified());
}

#[test]
fn a_command_modifies_the_scene_and_saving_clears_it() {
    let mut history = History::new(Scene::new());
    insert(&mut history, number("a", 1.0));
    assert!(history.is_modified());
    history.mark_saved();
    assert!(!history.is_modified());
}

#[test]
fn undoing_back_to_the_saved_state_is_not_a_modification() {
    let mut history = History::new(Scene::new());
    insert(&mut history, number("a", 1.0));
    history.mark_saved();
    insert(&mut history, number("b", 2.0));
    assert!(history.is_modified());
    history.undo();
    assert!(!history.is_modified());
    history.redo();
    assert!(history.is_modified());
}

#[test]
fn undoing_past_the_saved_state_is_a_modification() {
    let mut history = History::new(Scene::new());
    insert(&mut history, number("a", 1.0));
    history.mark_saved();
    history.undo();
    assert!(history.is_modified());
    history.redo();
    assert!(!history.is_modified());
}

#[test]
fn a_new_command_after_undoing_loses_the_saved_state_for_good() {
    let mut history = History::new(Scene::new());
    insert(&mut history, number("a", 1.0));
    insert(&mut history, number("b", 2.0));
    history.mark_saved();
    history.undo();
    history.undo();
    insert(&mut history, number("c", 3.0));
    assert!(history.is_modified());
    history.undo();
    assert!(history.is_modified());
    history.redo();
    assert!(history.is_modified());
}

#[test]
fn saving_closes_the_merge() {
    let mut history = History::new(Scene::new());
    let portrait = Command::SetCanvas(canvas(CanvasFormat::Portrait));
    history.execute_merging(portrait).unwrap();
    history.mark_saved();
    let square = Command::SetCanvas(canvas(CanvasFormat::Square));
    history.execute_merging(square).unwrap();
    assert!(history.is_modified());
    history.undo();
    assert!(!history.is_modified());
    assert_eq!(history.scene().canvas(), canvas(CanvasFormat::Portrait));
}

#[test]
fn a_group_is_checked_once_at_the_end() {
    let mut history = History::new(Scene::new());
    let a = insert(&mut history, number("a", 1.0));
    let b = insert(&mut history, copy_of("b", a));
    let group = Command::Group(vec![
        replace(a, copy_of("a", b)),
        replace(b, number("b", 2.0)),
    ]);
    assert_eq!(history.execute(group), Ok(()));
}

#[test]
fn a_point_on_itself_is_refused_as_a_cycle() {
    let mut history = History::new(Scene::new());
    let id = history.reserve_id().unwrap();
    let object = Object {
        name: "P".to_string(),
        origin: Origin::Mouse,
        construction: Construction::PointOn {
            object: id,
            parameter: Expr::Constant(Value::Real(0.5)),
        },
        style: ObjectStyle::default(),
    };
    let insert = Command::InsertObject {
        id,
        object: Box::new(object),
        index: 0,
    };
    assert_eq!(history.execute(insert), Err(CommandError::Cycle(id)));
    assert_eq!(history.scene().get(id), None);
}

#[test]
fn a_dragged_group_is_undone_at_once() {
    let mut scene = Scene::new();
    let a = scene.add(number("a", 1.0));
    let b = scene.add(number("b", 2.0));
    let mut history = History::new(scene.clone());
    let moved = |value: f64| {
        Command::Group(vec![
            Command::ReplaceObject {
                id: a,
                object: Box::new(number("a", value)),
            },
            Command::ReplaceObject {
                id: b,
                object: Box::new(number("b", value + 1.0)),
            },
        ])
    };
    history.execute_merging(moved(5.0)).unwrap();
    history.execute_merging(moved(7.0)).unwrap();
    history.close_merge();
    assert!(history.undo());
    assert_eq!(*history.scene(), scene);
    assert!(!history.can_undo());
}

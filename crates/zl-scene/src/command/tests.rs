use super::*;
use crate::{Construction, Expr, ObjectStyle, Origin, Value};

fn object() -> Box<Object> {
    Box::new(Object {
        name: "k".to_string(),
        origin: Origin::Mouse,
        construction: Construction::Number {
            value: Expr::Constant(Value::Real(0.0)),
        },
        style: ObjectStyle::default(),
    })
}

fn step() -> Step {
    Step {
        animations: Vec::new(),
        pause: 0.0,
    }
}

#[test]
fn changes_of_one_target_share_it() {
    let canvas = Command::SetCanvas(Canvas::default());
    assert!(canvas.same_target(&Command::SetCanvas(Canvas::default())));
    assert!(
        Command::SetActiveCamera(None).same_target(&Command::SetActiveCamera(Some(ObjectId(1))))
    );
    let replace = |id| Command::ReplaceObject {
        id: ObjectId(id),
        object: object(),
    };
    assert!(replace(1).same_target(&replace(1)));
    assert!(!replace(1).same_target(&replace(2)));
    let moving = |id, index| Command::MoveObject {
        id: ObjectId(id),
        index,
    };
    assert!(moving(1, 0).same_target(&moving(1, 3)));
    assert!(!moving(1, 0).same_target(&moving(2, 0)));
    let replace_step = |index| Command::ReplaceStep {
        index,
        step: step(),
    };
    assert!(replace_step(0).same_target(&replace_step(0)));
    assert!(!replace_step(0).same_target(&replace_step(1)));
}

#[test]
fn different_kinds_of_change_never_share_a_target() {
    let moving = Command::MoveObject {
        id: ObjectId(1),
        index: 0,
    };
    let replace = Command::ReplaceObject {
        id: ObjectId(1),
        object: object(),
    };
    assert!(!moving.same_target(&replace));
    assert!(!replace.same_target(&moving));
    assert!(!Command::SetCanvas(Canvas::default()).same_target(&Command::SetActiveCamera(None)));
}

#[test]
fn insertions_removals_and_groups_never_merge() {
    let commands = [
        Command::InsertObject {
            id: ObjectId(1),
            object: object(),
            index: 0,
        },
        Command::RemoveObject { id: ObjectId(1) },
        Command::InsertStep {
            index: 0,
            step: step(),
        },
        Command::RemoveStep { index: 0 },
        Command::Group(Vec::new()),
    ];
    for command in &commands {
        assert!(!command.same_target(command), "{command:?}");
    }
}

fn replacing(ids: &[u64]) -> Command {
    let mut commands = Vec::new();
    for id in ids {
        commands.push(Command::ReplaceObject {
            id: ObjectId(*id),
            object: object(),
        });
    }
    Command::Group(commands)
}

#[test]
fn groups_replacing_the_same_objects_share_a_target() {
    assert!(replacing(&[1, 2]).same_target(&replacing(&[2, 1])));
    assert!(!replacing(&[1, 2]).same_target(&replacing(&[1])));
    let single = Command::ReplaceObject {
        id: ObjectId(1),
        object: object(),
    };
    assert!(!replacing(&[1]).same_target(&single));
}

#[test]
fn a_group_that_does_more_than_replace_never_merges() {
    let mixed = Command::Group(vec![
        Command::ReplaceObject {
            id: ObjectId(1),
            object: object(),
        },
        Command::RemoveObject { id: ObjectId(2) },
    ]);
    assert!(!mixed.same_target(&mixed));
}

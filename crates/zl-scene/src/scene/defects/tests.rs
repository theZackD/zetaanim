use super::*;
use crate::{
    Command, Construction, Expr, History, Object, ObjectStyle, Origin, Property, UnaryOp, Value,
};
use std::time::{Duration, Instant};

fn with_value(name: &str, value: Expr) -> Object {
    Object {
        name: name.to_string(),
        origin: Origin::Mouse,
        construction: Construction::Number { value },
        style: ObjectStyle::default(),
    }
}

fn copy_of(name: &str, id: ObjectId) -> Object {
    let reference = Expr::Reference {
        object: id,
        property: Property::Value,
    };
    with_value(name, reference)
}

fn nested(depth: usize) -> Expr {
    let mut expr = Expr::Constant(Value::Real(1.0));
    for _ in 1..depth {
        expr = Expr::Unary {
            op: UnaryOp::Neg,
            arg: Box::new(expr),
        };
    }
    expr
}

fn ids(list: &[u64]) -> BTreeSet<ObjectId> {
    list.iter().map(|id| ObjectId(*id)).collect()
}

#[test]
fn cycle_members_are_exactly_the_objects_caught_in_cycles() {
    let mut scene = Scene::new();
    scene.add(copy_of("a", ObjectId(1)));
    scene.add(copy_of("b", ObjectId(0)));
    scene.add(copy_of("c", ObjectId(0)));
    scene.add(copy_of("d", ObjectId(3)));
    scene.add(copy_of("e", ObjectId(5)));
    scene.add(copy_of("f", ObjectId(6)));
    scene.add(copy_of("g", ObjectId(4)));
    scene.add(with_value("h", nested(1)));
    assert_eq!(scene.cycle_members(), ids(&[0, 1, 3, 4, 5, 6]));
}

#[test]
fn a_long_cycle_from_a_file_keeps_commands_fast() {
    let count = 5000;
    let mut scene = Scene::new();
    for index in 0..count {
        scene.add(copy_of("p", ObjectId((index + 1) % count)));
    }
    assert_eq!(scene.cycle_members().len(), count as usize);
    let mut history = History::new(scene);
    let id = history.reserve_id().unwrap();
    let command = Command::InsertObject {
        id,
        object: Box::new(with_value("q", nested(1))),
        index: 0,
    };
    let start = Instant::now();
    assert_eq!(history.execute(command), Ok(()));
    assert!(start.elapsed() < Duration::from_secs(2));
}

#[test]
fn an_object_deeper_than_the_file_allows_is_refused() {
    let mut history = History::new(Scene::new());
    let id = history.reserve_id().unwrap();
    let deepest = Command::InsertObject {
        id,
        object: Box::new(with_value("a", nested(MAX_EXPR_DEPTH))),
        index: 0,
    };
    assert_eq!(history.execute(deepest), Ok(()));
    let id = history.reserve_id().unwrap();
    let before = history.scene().clone();
    let too_deep = Command::InsertObject {
        id,
        object: Box::new(with_value("b", nested(MAX_EXPR_DEPTH + 1))),
        index: 0,
    };
    assert_eq!(history.execute(too_deep), Err(CommandError::TooDeep(id)));
    assert_eq!(*history.scene(), before);
    assert!(history.scene().to_zl().is_ok());
}

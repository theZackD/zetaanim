use super::*;
use std::f64::consts::PI;
use zl_scene::{ObjectStyle, Origin};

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

fn real(x: f64) -> Expr {
    Expr::Constant(Value::Real(x))
}

fn free(x: f64, y: f64) -> Object {
    object(Construction::Point {
        position: vector(x, y),
    })
}

fn segment(start: (f64, f64), end: (f64, f64)) -> Object {
    object(Construction::Segment {
        start: vector(start.0, start.1),
        end: vector(end.0, end.1),
    })
}

fn unit_circle() -> Object {
    object(Construction::Circle {
        center: vector(0.0, 0.0),
        radius: real(1.0),
    })
}

fn point_on(object_id: ObjectId, parameter: Expr) -> Object {
    object(Construction::PointOn {
        object: object_id,
        parameter,
    })
}

fn drag(point: ObjectId, kind: Kind) -> Drag {
    Drag {
        point,
        origin: DVec2::new(960.0, 540.0),
        revision: 0,
        kind,
    }
}

fn construction_of(command: Option<Command>) -> Construction {
    let Some(Command::ReplaceObject { object, .. }) = command else {
        panic!("expected a replacement, got {command:?}");
    };
    object.construction
}

#[test]
fn free_points_slide_and_points_on_objects_follow_them() {
    let mut scene = Scene::new();
    let a = scene.add(free(1.0, 2.0));
    let dependent = scene.add(object(Construction::Point {
        position: Expr::Reference {
            object: a,
            property: Property::Position,
        },
    }));
    let s = scene.add(segment((0.0, 0.0), (2.0, 0.0)));
    let on_segment = scene.add(point_on(s, real(0.25)));
    let alpha = scene.add(object(Construction::Number { value: real(0.0) }));
    let on_alpha = scene.add(point_on(
        s,
        Expr::Reference {
            object: alpha,
            property: Property::Value,
        },
    ));
    let beta = scene.add(object(Construction::Number {
        value: Expr::Reference {
            object: alpha,
            property: Property::Value,
        },
    }));
    let on_beta = scene.add(point_on(
        s,
        Expr::Reference {
            object: beta,
            property: Property::Value,
        },
    ));
    assert_eq!(
        movement(&scene, a),
        Some(Kind::Free {
            start: DVec3::new(1.0, 2.0, 0.0)
        })
    );
    assert_eq!(movement(&scene, dependent), None);
    assert_eq!(movement(&scene, on_segment), Some(Kind::Along));
    assert_eq!(
        movement(&scene, on_alpha),
        Some(Kind::Number { number: alpha })
    );
    assert_eq!(movement(&scene, on_beta), None);
    assert_eq!(movement(&scene, s), None);
    assert_eq!(movement(&scene, ObjectId(99)), None);
}

#[test]
fn a_free_point_moves_by_the_rounded_offset() {
    let mut scene = Scene::new();
    let a = scene.add(free(1.0, 2.0));
    let evaluated = scene.evaluate(0.0);
    let start = DVec3::new(1.0, 2.0, 0.0);
    let moved = command(
        &scene,
        &evaluated,
        drag(a, Kind::Free { start }),
        DVec2::new(1095.4, 540.0),
        1.0,
    );
    assert_eq!(
        construction_of(moved),
        Construction::Point {
            position: vector(2.003, 2.0)
        }
    );
    let still = command(
        &scene,
        &evaluated,
        drag(a, Kind::Free { start }),
        DVec2::new(960.0, 540.0),
        1.0,
    );
    assert_eq!(still, None);
}

#[test]
fn a_point_on_a_segment_slides_along_it() {
    let mut scene = Scene::new();
    let s = scene.add(segment((0.0, 0.0), (2.0, 0.0)));
    let p = scene.add(point_on(s, real(0.25)));
    let evaluated = scene.evaluate(0.0);
    let moved = command(
        &scene,
        &evaluated,
        drag(p, Kind::Along),
        DVec2::new(1095.0, 600.0),
        1.0,
    );
    assert_eq!(
        construction_of(moved),
        Construction::PointOn {
            object: s,
            parameter: real(0.5)
        }
    );
}

#[test]
fn a_point_on_a_circle_keeps_turning_past_pi() {
    let mut scene = Scene::new();
    let c = scene.add(unit_circle());
    let p = scene.add(point_on(c, real(3.1)));
    let evaluated = scene.evaluate(0.0);
    let angle = PI + 0.05;
    let pointer = DVec2::new(960.0 + 135.0 * angle.cos(), 540.0 - 135.0 * angle.sin());
    let moved = command(&scene, &evaluated, drag(p, Kind::Along), pointer, 1.0);
    let Construction::PointOn {
        parameter: Expr::Constant(Value::Real(parameter)),
        ..
    } = construction_of(moved)
    else {
        panic!("expected a point on an object");
    };
    assert_eq!(parameter, 3.192);
}

#[test]
fn a_point_on_a_graph_slides_along_it() {
    let mut scene = Scene::new();
    let x = || Expr::Variable("x".to_string());
    let g = scene.add(object(Construction::Graph {
        variable: "x".to_string(),
        expression: Expr::Binary {
            op: zl_scene::BinaryOp::Mul,
            left: Box::new(x()),
            right: Box::new(x()),
        },
        from: real(-2.0),
        to: real(2.0),
    }));
    let p = scene.add(point_on(g, real(0.5)));
    let evaluated = scene.evaluate(0.0);
    let pointer = DVec2::new(960.0 + 135.0, 540.0 - 135.0);
    let moved = command(&scene, &evaluated, drag(p, Kind::Along), pointer, 1.0);
    assert_eq!(
        construction_of(moved),
        Construction::PointOn {
            object: g,
            parameter: real(1.0)
        }
    );
}

#[test]
fn a_point_whose_parameter_is_a_number_changes_the_number() {
    let mut scene = Scene::new();
    let alpha = scene.add(object(Construction::Number { value: real(0.0) }));
    let c = scene.add(unit_circle());
    let p = scene.add(point_on(
        c,
        Expr::Reference {
            object: alpha,
            property: Property::Value,
        },
    ));
    let evaluated = scene.evaluate(0.0);
    let moved = command(
        &scene,
        &evaluated,
        drag(p, Kind::Number { number: alpha }),
        DVec2::new(960.0, 405.0),
        1.0,
    );
    let Some(Command::ReplaceObject { id, object }) = moved else {
        panic!("expected a replacement");
    };
    assert_eq!(id, alpha);
    assert_eq!(
        object.construction,
        Construction::Number { value: real(1.571) }
    );
}

#[test]
fn cancelling_a_drag_puts_the_point_back() {
    let mut scene = Scene::new();
    let a = scene.add(free(1.0, 2.0));
    let mut document = Document::new(scene.clone(), None);
    assert!(!cancel(&mut document));
    assert!(start(&mut document, a, DVec2::new(960.0, 540.0)));
    assert!(cancel(&mut document));
    assert!(!document.history.can_undo());
    assert!(start(&mut document, a, DVec2::new(960.0, 540.0)));
    let moved = Command::ReplaceObject {
        id: a,
        object: Box::new(free(3.0, 2.0)),
    };
    document.execute_merging(moved).unwrap();
    assert!(cancel(&mut document));
    assert_eq!(*document.history.scene(), scene);
    assert!(document.drag().is_none());
}

#[test]
fn only_movable_points_start_a_drag() {
    let mut scene = Scene::new();
    let s = scene.add(segment((0.0, 0.0), (2.0, 0.0)));
    let mut document = Document::new(scene, None);
    assert!(!start(&mut document, s, DVec2::new(960.0, 540.0)));
    assert!(document.drag().is_none());
    assert!(!can_move(document.history.scene(), &BTreeSet::new(), s));
}

fn position(id: ObjectId) -> Expr {
    Expr::Reference {
        object: id,
        property: Property::Position,
    }
}

fn segment_between(a: ObjectId, b: ObjectId) -> Object {
    object(Construction::Segment {
        start: position(a),
        end: position(b),
    })
}

#[test]
fn a_line_or_a_selection_moves_all_its_free_points() {
    let mut scene = Scene::new();
    let a = scene.add(free(0.0, 0.0));
    let b = scene.add(free(2.0, 0.0));
    let c = scene.add(free(5.0, 5.0));
    let ab = scene.add(segment_between(a, b));
    let starts = |ids: &[(ObjectId, (f64, f64))]| Kind::Many {
        points: ids
            .iter()
            .map(|(id, (x, y))| (*id, DVec3::new(*x, *y, 0.0)))
            .collect(),
    };
    assert_eq!(
        plan(&scene, &BTreeSet::new(), ab),
        Some(starts(&[(a, (0.0, 0.0)), (b, (2.0, 0.0))]))
    );
    assert_eq!(
        plan(&scene, &BTreeSet::from([ab, c]), ab),
        Some(starts(&[(a, (0.0, 0.0)), (b, (2.0, 0.0)), (c, (5.0, 5.0))]))
    );
    assert_eq!(
        plan(&scene, &BTreeSet::from([c]), ab),
        Some(starts(&[(a, (0.0, 0.0)), (b, (2.0, 0.0))]))
    );
    assert_eq!(
        plan(&scene, &BTreeSet::new(), a),
        Some(Kind::Free {
            start: DVec3::new(0.0, 0.0, 0.0)
        })
    );
}

#[test]
fn a_line_moves_only_if_it_depends_on_free_points() {
    let mut scene = Scene::new();
    let a = scene.add(free(0.0, 0.0));
    let m = scene.add(object(Construction::Point {
        position: position(a),
    }));
    let n = scene.add(object(Construction::Point {
        position: position(a),
    }));
    let mn = scene.add(segment_between(m, n));
    let hidden_base = scene.add(segment((0.0, 0.0), (1.0, 0.0)));
    assert!(can_move(&scene, &BTreeSet::new(), mn));
    assert!(!can_move(&scene, &BTreeSet::new(), hidden_base));
    assert!(!can_move(&scene, &BTreeSet::new(), m));
}

#[test]
fn a_moved_line_replaces_all_its_points_in_one_group() {
    let mut scene = Scene::new();
    let a = scene.add(free(0.0, 0.0));
    let b = scene.add(free(2.0, 0.0));
    let ab = scene.add(segment_between(a, b));
    let evaluated = scene.evaluate(0.0);
    let kind = plan(&scene, &BTreeSet::new(), ab).unwrap();
    let moved = command(
        &scene,
        &evaluated,
        drag(ab, kind.clone()),
        DVec2::new(1095.0, 540.0),
        1.0,
    );
    let Some(Command::Group(commands)) = moved else {
        panic!("expected a group, got {moved:?}");
    };
    let expected = [(a, (1.0, 0.0)), (b, (3.0, 0.0))];
    assert_eq!(commands.len(), expected.len());
    for (command, (id, (x, y))) in commands.into_iter().zip(expected) {
        let Command::ReplaceObject {
            id: replaced,
            object,
        } = command
        else {
            panic!("expected a replacement");
        };
        assert_eq!(replaced, id);
        assert_eq!(
            object.construction,
            Construction::Point {
                position: vector(x, y)
            }
        );
    }
    let still = command(
        &scene,
        &evaluated,
        drag(ab, kind),
        DVec2::new(960.0, 540.0),
        1.0,
    );
    assert_eq!(still, None);
}

use super::*;
use zl_scene::{DVec3, Expr, Origin, Property, Value};

fn object(construction: Construction, style: ObjectStyle) -> Object {
    Object {
        name: "X".to_string(),
        origin: Origin::Mouse,
        construction,
        style,
    }
}

fn point(x: f64, point_radius: f64) -> Object {
    object(
        Construction::Point {
            position: Expr::Constant(Value::Vector(DVec3::new(x, 0.0, 0.0))),
        },
        ObjectStyle {
            point_radius,
            ..ObjectStyle::default()
        },
    )
}

fn segment(a: ObjectId, b: ObjectId) -> Object {
    let position = |id: ObjectId| Expr::Reference {
        object: id,
        property: Property::Position,
    };
    object(
        Construction::Segment {
            start: position(a),
            end: position(b),
        },
        ObjectStyle::default(),
    )
}

fn scene_with_points_and_segment() -> (Scene, ObjectId, ObjectId, ObjectId) {
    let mut scene = Scene::new();
    let a = scene.add(point(0.0, 8.0));
    let b = scene.add(point(1.0, 12.0));
    let s = scene.add(segment(a, b));
    (scene, a, b, s)
}

fn replaced(command: Option<Command>) -> Vec<(ObjectId, ObjectStyle)> {
    let Some(Command::Group(commands)) = command else {
        panic!("expected a group, got {command:?}");
    };
    commands
        .into_iter()
        .map(|command| {
            let Command::ReplaceObject { id, object } = command else {
                panic!("expected a replacement, got {command:?}");
            };
            (id, object.style)
        })
        .collect()
}

#[test]
fn shared_values_are_absent_the_same_or_mixed() {
    assert_eq!(Shared::<f64>::of(&[]), Shared::Absent);
    assert_eq!(Shared::of(&[4.0, 4.0]), Shared::Same(4.0));
    assert_eq!(Shared::of(&[4.0, 2.0, 4.0]), Shared::Mixed { first: 4.0 });
}

#[test]
fn the_summary_reads_each_setting_on_the_objects_it_concerns() {
    let (scene, a, b, s) = scene_with_points_and_segment();
    assert_eq!(
        summary(&scene, &BTreeSet::from([a, b, s])),
        Summary {
            color: Shared::Same(None),
            width: Shared::Same(4.0),
            line: Shared::Same(LineStyle::Solid),
            point_radius: Shared::Mixed { first: 8.0 },
        }
    );
    assert_eq!(
        summary(&scene, &BTreeSet::from([a])),
        Summary {
            color: Shared::Same(None),
            width: Shared::Absent,
            line: Shared::Absent,
            point_radius: Shared::Same(8.0),
        }
    );
}

#[test]
fn a_change_replaces_only_the_objects_it_concerns() {
    let (scene, a, b, s) = scene_with_points_and_segment();
    let all = BTreeSet::from([a, b, s]);
    let widened = replaced(command(&scene, &all, Change::Width(6.0)));
    assert_eq!(widened.len(), 1);
    assert_eq!(widened[0].0, s);
    assert_eq!(widened[0].1.width, 6.0);
    let dashed = replaced(command(&scene, &all, Change::Line(LineStyle::Dashed)));
    assert_eq!(dashed[0].1.line, LineStyle::Dashed);
    let red = Swatch::Red.color();
    let colored = replaced(command(&scene, &all, Change::Color(Some(red))));
    assert_eq!(colored.len(), 3);
    assert!(colored.iter().all(|(_, style)| style.color == Some(red)));
}

#[test]
fn a_change_keeps_every_concerned_object_so_a_gesture_merges() {
    let (scene, a, b, s) = scene_with_points_and_segment();
    let resized = replaced(command(
        &scene,
        &BTreeSet::from([a, b, s]),
        Change::PointRadius(8.0),
    ));
    let ids: Vec<ObjectId> = resized.iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, vec![a, b]);
    assert!(resized.iter().all(|(_, style)| style.point_radius == 8.0));
}

#[test]
fn a_change_that_changes_nothing_sends_no_command() {
    let (scene, a, b, s) = scene_with_points_and_segment();
    let all = BTreeSet::from([a, b, s]);
    assert_eq!(command(&scene, &all, Change::Color(None)), None);
    assert_eq!(command(&scene, &all, Change::Width(4.0)), None);
    assert_eq!(
        command(&scene, &BTreeSet::from([a]), Change::Width(6.0)),
        None
    );
}

#[test]
fn a_selection_draws_something_unless_it_holds_only_hidden_objects() {
    let (mut scene, a, _, _) = scene_with_points_and_segment();
    let n = scene.add(object(
        Construction::Number {
            value: Expr::Constant(Value::Real(1.0)),
        },
        ObjectStyle::default(),
    ));
    assert!(!draws(&scene, &BTreeSet::from([n])));
    assert!(draws(&scene, &BTreeSet::from([n, a])));
    assert!(!draws(&scene, &BTreeSet::new()));
}

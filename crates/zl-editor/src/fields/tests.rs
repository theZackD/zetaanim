use super::*;
use zl_scene::{ObjectId, Value};

fn real(x: f64) -> Expr {
    Expr::Constant(Value::Real(x))
}

fn listed(construction: &Construction) -> Vec<(Field, Expr)> {
    fields(construction)
        .into_iter()
        .map(|(field, expr)| (field, expr.clone()))
        .collect()
}

#[test]
fn each_construction_lists_its_formulas_in_order() {
    let cases = [
        (
            Construction::Point {
                position: real(1.0),
            },
            vec![(Field::Position, real(1.0))],
        ),
        (
            Construction::PointOn {
                object: ObjectId(1),
                parameter: real(1.0),
            },
            vec![(Field::Parameter, real(1.0))],
        ),
        (
            Construction::Number { value: real(1.0) },
            vec![(Field::Value, real(1.0))],
        ),
        (
            Construction::Segment {
                start: real(1.0),
                end: real(2.0),
            },
            vec![(Field::Start, real(1.0)), (Field::End, real(2.0))],
        ),
        (
            Construction::Circle {
                center: real(1.0),
                radius: real(2.0),
            },
            vec![(Field::Center, real(1.0)), (Field::Radius, real(2.0))],
        ),
        (
            Construction::Graph {
                variable: "x".to_string(),
                expression: real(1.0),
                from: real(2.0),
                to: real(3.0),
            },
            vec![
                (Field::Function, real(1.0)),
                (Field::From, real(2.0)),
                (Field::To, real(3.0)),
            ],
        ),
        (
            Construction::Curve {
                variable: "t".to_string(),
                position: real(1.0),
                from: real(2.0),
                to: real(3.0),
            },
            vec![
                (Field::Position, real(1.0)),
                (Field::From, real(2.0)),
                (Field::To, real(3.0)),
            ],
        ),
        (
            Construction::Camera {
                center: real(1.0),
                extent: real(2.0),
            },
            vec![(Field::Center, real(1.0)), (Field::Extent, real(2.0))],
        ),
    ];
    for (construction, expected) in cases {
        assert_eq!(listed(&construction), expected, "{construction:?}");
    }
}

#[test]
fn only_graphs_and_curves_bind_a_variable() {
    let curve = Construction::Curve {
        variable: "s".to_string(),
        position: real(0.0),
        from: real(0.0),
        to: real(1.0),
    };
    assert_eq!(bound_variable(&curve), Some("s"));
    assert_eq!(
        bound_variable(&Construction::Number { value: real(0.0) }),
        None
    );
}

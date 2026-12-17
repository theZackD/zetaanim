use super::*;
use crate::{BuiltInFn, Construction, Object, ObjectId, ObjectStyle, Origin, Property};
use glam::DVec3;
use num_complex::Complex;

fn object(name: &str, construction: Construction) -> Object {
    Object {
        name: name.to_string(),
        origin: Origin::Mouse,
        construction,
        style: ObjectStyle::default(),
    }
}

fn real(x: f64) -> Expr {
    Expr::Constant(Value::Real(x))
}

fn name(text: &str) -> Expr {
    Expr::Variable(text.to_string())
}

fn binary(op: BinaryOp, left: Expr, right: Expr) -> Expr {
    Expr::Binary {
        op,
        left: Box::new(left),
        right: Box::new(right),
    }
}

fn add(left: Expr, right: Expr) -> Expr {
    binary(BinaryOp::Add, left, right)
}

fn sub(left: Expr, right: Expr) -> Expr {
    binary(BinaryOp::Sub, left, right)
}

fn mul(left: Expr, right: Expr) -> Expr {
    binary(BinaryOp::Mul, left, right)
}

fn div(left: Expr, right: Expr) -> Expr {
    binary(BinaryOp::Div, left, right)
}

fn pow(left: Expr, right: Expr) -> Expr {
    binary(BinaryOp::Pow, left, right)
}

fn neg(arg: Expr) -> Expr {
    Expr::Unary {
        op: UnaryOp::Neg,
        arg: Box::new(arg),
    }
}

fn call(function: BuiltInFn, args: Vec<Expr>) -> Expr {
    Expr::Call {
        callee: Callee::BuiltIn(function),
        args,
    }
}

fn pi() -> Expr {
    Expr::MathConstant(MathConstant::Pi)
}

fn text(expr: &Expr) -> String {
    formula_text(&Scene::new().formula(expr))
}

#[test]
fn numbers_use_a_decimal_point_and_their_shortest_writing() {
    assert_eq!(text(&real(2.0)), "2");
    assert_eq!(text(&real(0.41)), "0.41");
    assert_eq!(text(&real(-3.5)), "-3.5");
    assert_eq!(text(&real(0.1 + 0.2)), "0.30000000000000004");
}

#[test]
fn constants_variables_and_time_are_written_by_name() {
    assert_eq!(text(&pi()), "pi");
    assert_eq!(text(&Expr::MathConstant(MathConstant::E)), "e");
    assert_eq!(text(&name("t")), "t");
    assert_eq!(text(&Expr::Time), "time");
}

#[test]
fn a_number_before_a_name_or_a_parenthesis_multiplies_implicitly() {
    assert_eq!(text(&mul(real(2.0), pi())), "2pi");
    assert_eq!(text(&mul(real(0.41), name("alpha"))), "0.41alpha");
    assert_eq!(text(&mul(real(3.0), add(name("x"), real(1.0)))), "3(x + 1)");
    assert_eq!(
        text(&mul(real(2.0), call(BuiltInFn::Sin, vec![name("x")]))),
        "2sin(x)"
    );
    assert_eq!(text(&mul(real(2.0), real(3.0))), "2*3");
    assert_eq!(text(&mul(name("x"), real(2.0))), "x*2");
    assert_eq!(text(&mul(name("x"), name("y"))), "x*y");
}

#[test]
fn parentheses_appear_only_where_the_tree_needs_them() {
    let (a, b, c) = (|| name("a"), || name("b"), || name("c"));
    assert_eq!(text(&add(mul(a(), b()), c())), "a*b + c");
    assert_eq!(text(&mul(add(a(), b()), c())), "(a + b)*c");
    assert_eq!(text(&sub(a(), add(b(), c()))), "a - (b + c)");
    assert_eq!(text(&sub(sub(a(), b()), c())), "a - b - c");
    assert_eq!(text(&div(a(), mul(b(), c()))), "a / (b*c)");
    assert_eq!(text(&pow(a(), pow(b(), c()))), "a^b^c");
    assert_eq!(text(&pow(pow(a(), b()), c())), "(a^b)^c");
}

#[test]
fn a_minus_sign_is_wrapped_after_an_operator_and_under_a_power() {
    let x = || name("x");
    assert_eq!(text(&neg(pow(x(), real(2.0)))), "-x^2");
    assert_eq!(text(&pow(neg(x()), real(2.0))), "(-x)^2");
    assert_eq!(text(&pow(real(-2.0), real(2.0))), "(-2)^2");
    assert_eq!(text(&pow(real(2.0), neg(x()))), "2^(-x)");
    assert_eq!(text(&sub(x(), real(-1.0))), "x - (-1)");
    assert_eq!(text(&mul(real(2.0), neg(x()))), "2(-x)");
    assert_eq!(text(&neg(neg(x()))), "-(-x)");
    assert_eq!(text(&neg(add(x(), real(1.0)))), "-(x + 1)");
    assert_eq!(text(&add(neg(x()), real(1.0))), "-x + 1");
}

#[test]
fn points_and_complex_numbers_are_written_as_typed() {
    assert_eq!(
        text(&Expr::Constant(Value::Vector(DVec3::new(1.0, -2.5, 0.0)))),
        "(1, -2.5)"
    );
    assert_eq!(
        text(&Expr::Constant(Value::Vector(DVec3::new(1.0, 2.0, 3.0)))),
        "(1, 2, 3)"
    );
    let vector = Expr::Vector {
        x: Box::new(call(BuiltInFn::Cos, vec![name("t")])),
        y: Box::new(call(BuiltInFn::Sin, vec![name("t")])),
        z: Box::new(real(0.0)),
    };
    assert_eq!(text(&vector), "(cos(t), sin(t))");
    let complex = |re, im| Expr::Constant(Value::Complex(Complex::new(re, im)));
    assert_eq!(text(&complex(0.0, 1.0)), "i");
    assert_eq!(text(&complex(0.0, -1.0)), "-i");
    assert_eq!(text(&complex(0.0, 2.0)), "2i");
    assert_eq!(text(&complex(1.0, -2.0)), "1 - 2i");
    assert_eq!(text(&mul(complex(1.0, 2.0), name("z"))), "(1 + 2i)*z");
}

#[test]
fn references_use_the_name_and_a_function_for_other_properties() {
    let mut scene = Scene::new();
    let c = scene.add(object(
        "C_1",
        Construction::Point {
            position: real(0.0),
        },
    ));
    let alpha = scene.add(object("alpha", Construction::Number { value: real(0.0) }));
    let circle = scene.add(object(
        "c",
        Construction::Circle {
            center: real(0.0),
            radius: real(1.0),
        },
    ));
    let reference = |object, property| Expr::Reference { object, property };
    let expr = add(
        reference(c, Property::Position),
        mul(
            reference(circle, Property::Radius),
            Expr::Vector {
                x: Box::new(call(
                    BuiltInFn::Cos,
                    vec![reference(alpha, Property::Value)],
                )),
                y: Box::new(call(
                    BuiltInFn::Sin,
                    vec![reference(alpha, Property::Value)],
                )),
                z: Box::new(real(0.0)),
            },
        ),
    );
    let pieces = scene.formula(&expr);
    assert_eq!(
        formula_text(&pieces),
        "C_1 + radius(c)*(cos(alpha), sin(alpha))"
    );
    assert_eq!(pieces[0], FormulaPiece::Name("C_1".to_string()));
    assert_eq!(
        formula_text(&scene.formula(&reference(ObjectId(99), Property::Value))),
        "?"
    );
    assert_eq!(text(&call(BuiltInFn::X, vec![name("P")])), "x(P)");
}

#[test]
fn the_operators_are_pieces_of_their_own() {
    let pieces = Scene::new().formula(&sub(mul(real(2.0), pi()), neg(name("x"))));
    assert_eq!(
        pieces,
        [
            FormulaPiece::Text("2".to_string()),
            FormulaPiece::Name("pi".to_string()),
            FormulaPiece::Operator(BinaryOp::Sub),
            FormulaPiece::Text("(".to_string()),
            FormulaPiece::Minus,
            FormulaPiece::Name("x".to_string()),
            FormulaPiece::Text(")".to_string()),
        ]
    );
}

use super::*;
use crate::{BinaryOp, BuiltInFn, Callee, ObjectId, UnaryOp};
use glam::DVec3;
use num_complex::Complex;
use std::f64::consts::{FRAC_PI_2, PI};

const EPS: f64 = 1e-12;

fn real(x: f64) -> Value {
    Value::Real(x)
}

fn complex(re: f64, im: f64) -> Value {
    Value::Complex(Complex::new(re, im))
}

fn vector(x: f64, y: f64, z: f64) -> Value {
    Value::Vector(DVec3::new(x, y, z))
}

fn constant(value: Value) -> Expr {
    Expr::Constant(value)
}

fn reference(id: u64, property: Property) -> Expr {
    Expr::Reference {
        object: ObjectId(id),
        property,
    }
}

fn call(f: BuiltInFn, args: Vec<Expr>) -> Expr {
    Expr::Call {
        callee: Callee::BuiltIn(f),
        args,
    }
}

fn binary(op: BinaryOp, left: Expr, right: Expr) -> Expr {
    Expr::Binary {
        op,
        left: Box::new(left),
        right: Box::new(right),
    }
}

fn neg(arg: Expr) -> Expr {
    Expr::Unary {
        op: UnaryOp::Neg,
        arg: Box::new(arg),
    }
}

fn vector_expr(x: Expr, y: Expr, z: Expr) -> Expr {
    Expr::Vector {
        x: Box::new(x),
        y: Box::new(y),
        z: Box::new(z),
    }
}

fn point(position: Expr) -> Construction {
    Construction::Point { position }
}

fn number(value: Expr) -> Construction {
    Construction::Number { value }
}

fn segment(start: Expr, end: Expr) -> Construction {
    Construction::Segment { start, end }
}

fn circle(center: Expr, radius: Expr) -> Construction {
    Construction::Circle { center, radius }
}

fn all_properties() -> [Property; 8] {
    let all = [
        Property::Value,
        Property::Position,
        Property::Start,
        Property::End,
        Property::Center,
        Property::Radius,
        Property::Extent,
        Property::Parameter,
    ];
    for property in all {
        match property {
            Property::Value
            | Property::Position
            | Property::Start
            | Property::End
            | Property::Center
            | Property::Radius
            | Property::Extent
            | Property::Parameter => {}
        }
    }
    all
}

fn ctx_with(entries: &[(u64, ObjectValue)]) -> EvalContext {
    EvalContext {
        objects: entries
            .iter()
            .map(|(id, object)| (ObjectId(*id), object.clone()))
            .collect(),
        ..EvalContext::default()
    }
}

fn property_of(result: Option<ObjectValue>, property: Property) -> Value {
    match result {
        Some(object) => match object.property(property) {
            Some(value) => value,
            None => panic!("{object:?} has no {property:?}"),
        },
        None => panic!("expected a defined object with {property:?}"),
    }
}

fn assert_vector_close(value: Value, x: f64, y: f64, z: f64) {
    let Value::Vector(p) = value else {
        panic!("expected a vector, got {value:?}");
    };
    assert!(
        (p.x - x).abs() < EPS && (p.y - y).abs() < EPS && (p.z - z).abs() < EPS,
        "{p} != ({x}, {y}, {z})"
    );
}

fn assert_real_close(value: Value, expected: f64) {
    let Value::Real(x) = value else {
        panic!("expected a real, got {value:?}");
    };
    assert!((x - expected).abs() < EPS, "{x} != {expected}");
}

#[test]
fn object_value_answers_only_its_own_properties() {
    let cases = [
        (
            ObjectValue::Number(complex(0.5, 14.13)),
            vec![(Property::Value, complex(0.5, 14.13))],
        ),
        (
            ObjectValue::Point(DVec3::new(1.0, -2.0, 3.0)),
            vec![(Property::Position, vector(1.0, -2.0, 3.0))],
        ),
        (
            ObjectValue::Segment {
                start: DVec3::new(1.0, 2.0, 0.0),
                end: DVec3::new(-3.0, 4.0, 5.0),
            },
            vec![
                (Property::Start, vector(1.0, 2.0, 0.0)),
                (Property::End, vector(-3.0, 4.0, 5.0)),
            ],
        ),
        (
            ObjectValue::Circle {
                center: DVec3::new(1.0, 1.0, 0.0),
                radius: 2.5,
            },
            vec![
                (Property::Center, vector(1.0, 1.0, 0.0)),
                (Property::Radius, real(2.5)),
            ],
        ),
        (circle_curve(), vec![]),
        (
            ObjectValue::Camera {
                center: DVec3::new(2.0, -1.0, 0.0),
                extent: 6.0,
            },
            vec![
                (Property::Center, vector(2.0, -1.0, 0.0)),
                (Property::Extent, real(6.0)),
            ],
        ),
    ];
    for (object, answers) in &cases {
        for property in all_properties() {
            let expected = answers
                .iter()
                .find(|(answered, _)| *answered == property)
                .map(|(_, value)| value.clone());
            assert_eq!(
                object.property(property),
                expected,
                "{object:?} asked for {property:?}"
            );
        }
    }
}

#[test]
fn point_with_constant_position_exposes_its_position() {
    let mut ctx = EvalContext::default();
    assert_eq!(
        point(constant(vector(1.0, -2.0, 3.0))).evaluate(&mut ctx),
        Some(ObjectValue::Point(DVec3::new(1.0, -2.0, 3.0)))
    );
}

#[test]
fn point_on_unit_circle_from_a_number() {
    let mut ctx = ctx_with(&[(0, ObjectValue::Number(real(FRAC_PI_2)))]);
    let theta = || reference(0, Property::Value);
    let position = vector_expr(
        call(BuiltInFn::Cos, vec![theta()]),
        call(BuiltInFn::Sin, vec![theta()]),
        constant(real(0.0)),
    );
    let value = property_of(point(position).evaluate(&mut ctx), Property::Position);
    assert_vector_close(value, 0.0, 1.0, 0.0);
}

#[test]
fn point_copies_another_point_position() {
    let mut ctx = ctx_with(&[(0, ObjectValue::Point(DVec3::new(4.0, 5.0, 0.0)))]);
    assert_eq!(
        point(reference(0, Property::Position)).evaluate(&mut ctx),
        Some(ObjectValue::Point(DVec3::new(4.0, 5.0, 0.0)))
    );
}

#[test]
fn point_from_complex_through_explicit_conversion() {
    let mut ctx = ctx_with(&[(0, ObjectValue::Number(complex(0.5, 14.13)))]);
    let position = call(BuiltInFn::ToPoint, vec![reference(0, Property::Value)]);
    assert_eq!(
        point(position).evaluate(&mut ctx),
        Some(ObjectValue::Point(DVec3::new(0.5, 14.13, 0.0)))
    );
}

#[test]
fn point_with_number_position_is_undefined() {
    let mut ctx = EvalContext::default();
    assert_eq!(point(constant(real(2.0))).evaluate(&mut ctx), None);
}

#[test]
fn point_rejects_complex_even_with_zero_imaginary_part() {
    let mut ctx = EvalContext::default();
    assert_eq!(point(constant(complex(1.0, 2.0))).evaluate(&mut ctx), None);
    assert_eq!(point(constant(complex(3.0, 0.0))).evaluate(&mut ctx), None);
}

#[test]
fn point_referencing_a_number_is_undefined() {
    let mut ctx = ctx_with(&[
        (0, ObjectValue::Number(real(3.0))),
        (1, ObjectValue::Number(complex(1.0, 1.0))),
    ]);
    assert_eq!(
        point(reference(0, Property::Value)).evaluate(&mut ctx),
        None
    );
    assert_eq!(
        point(reference(1, Property::Value)).evaluate(&mut ctx),
        None
    );
}

#[test]
fn point_with_undefined_position_is_undefined() {
    let mut ctx = EvalContext::default();
    let missing = reference(7, Property::Position);
    let division_by_zero = vector_expr(
        binary(BinaryOp::Div, constant(real(1.0)), constant(real(0.0))),
        constant(real(0.0)),
        constant(real(0.0)),
    );
    assert_eq!(point(missing).evaluate(&mut ctx), None);
    assert_eq!(point(division_by_zero).evaluate(&mut ctx), None);
}

#[test]
fn number_with_real_value() {
    let mut ctx = EvalContext::default();
    assert_eq!(
        number(constant(real(0.7))).evaluate(&mut ctx),
        Some(ObjectValue::Number(real(0.7)))
    );
}

#[test]
fn number_with_complex_value() {
    let mut ctx = EvalContext::default();
    assert_eq!(
        number(constant(complex(0.5, 14.13))).evaluate(&mut ctx),
        Some(ObjectValue::Number(complex(0.5, 14.13)))
    );
}

#[test]
fn number_keeps_complex_with_zero_imaginary_part() {
    let mut ctx = EvalContext::default();
    assert_eq!(
        number(constant(complex(2.0, 0.0))).evaluate(&mut ctx),
        Some(ObjectValue::Number(complex(2.0, 0.0)))
    );
}

#[test]
fn number_defined_by_another_number() {
    let mut ctx = ctx_with(&[(0, ObjectValue::Number(real(2.0)))]);
    let value = binary(
        BinaryOp::Add,
        binary(
            BinaryOp::Mul,
            constant(real(2.0)),
            reference(0, Property::Value),
        ),
        constant(real(1.0)),
    );
    assert_eq!(
        number(value).evaluate(&mut ctx),
        Some(ObjectValue::Number(real(5.0)))
    );
}

#[test]
fn number_with_vector_value_is_undefined() {
    let mut ctx = EvalContext::default();
    assert_eq!(
        number(constant(vector(1.0, 2.0, 0.0))).evaluate(&mut ctx),
        None
    );
}

#[test]
fn number_referencing_a_point_position_is_undefined() {
    let mut ctx = ctx_with(&[(0, ObjectValue::Point(DVec3::new(1.0, 2.0, 0.0)))]);
    assert_eq!(
        number(reference(0, Property::Position)).evaluate(&mut ctx),
        None
    );
}

#[test]
fn reference_to_a_property_the_object_does_not_have_is_undefined() {
    let mut ctx = ctx_with(&[
        (0, ObjectValue::Point(DVec3::new(1.0, 2.0, 0.0))),
        (1, ObjectValue::Number(real(3.0))),
    ]);
    assert_eq!(
        number(reference(0, Property::Value)).evaluate(&mut ctx),
        None
    );
    assert_eq!(
        point(reference(1, Property::Position)).evaluate(&mut ctx),
        None
    );
}

#[test]
fn number_with_undefined_value_is_undefined() {
    let mut ctx = EvalContext::default();
    let sqrt_of_negative_real = call(BuiltInFn::Sqrt, vec![constant(real(-1.0))]);
    assert_eq!(number(sqrt_of_negative_real).evaluate(&mut ctx), None);
    assert_eq!(
        number(reference(3, Property::Value)).evaluate(&mut ctx),
        None
    );
}

#[test]
fn non_finite_constants_make_objects_undefined() {
    let mut ctx = EvalContext::default();
    assert_eq!(
        number(constant(real(f64::INFINITY))).evaluate(&mut ctx),
        None
    );
    assert_eq!(number(constant(real(f64::NAN))).evaluate(&mut ctx), None);
    assert_eq!(
        number(constant(complex(0.0, f64::INFINITY))).evaluate(&mut ctx),
        None
    );
    assert_eq!(
        point(constant(vector(f64::INFINITY, 0.0, 0.0))).evaluate(&mut ctx),
        None
    );
}

#[test]
fn non_finite_referenced_values_make_objects_undefined() {
    let mut ctx = ctx_with(&[
        (0, ObjectValue::Number(real(f64::NAN))),
        (1, ObjectValue::Point(DVec3::new(0.0, f64::INFINITY, 0.0))),
    ]);
    assert_eq!(
        number(reference(0, Property::Value)).evaluate(&mut ctx),
        None
    );
    assert_eq!(
        point(reference(1, Property::Position)).evaluate(&mut ctx),
        None
    );
}

#[test]
fn evaluated_values_never_carry_negative_zero() {
    let mut ctx = EvalContext::default();
    let value = property_of(
        number(neg(constant(real(0.0)))).evaluate(&mut ctx),
        Property::Value,
    );
    let Value::Real(x) = value else {
        panic!("expected a real, got {value:?}");
    };
    assert!(!x.is_sign_negative());
    let value = property_of(
        number(neg(constant(complex(4.0, 0.0)))).evaluate(&mut ctx),
        Property::Value,
    );
    let Value::Complex(z) = value else {
        panic!("expected a complex, got {value:?}");
    };
    assert!(!z.im.is_sign_negative());
    let value = property_of(
        point(neg(constant(vector(0.0, 0.0, 0.0)))).evaluate(&mut ctx),
        Property::Position,
    );
    let Value::Vector(p) = value else {
        panic!("expected a vector, got {value:?}");
    };
    assert!(!p.x.is_sign_negative() && !p.y.is_sign_negative() && !p.z.is_sign_negative());
}

#[test]
fn segment_exposes_each_endpoint_under_its_own_property() {
    let mut ctx = EvalContext::default();
    let result = segment(
        constant(vector(1.0, 2.0, 0.0)),
        constant(vector(-3.0, 4.0, 5.0)),
    )
    .evaluate(&mut ctx);
    assert_eq!(
        result,
        Some(ObjectValue::Segment {
            start: DVec3::new(1.0, 2.0, 0.0),
            end: DVec3::new(-3.0, 4.0, 5.0),
        })
    );
    assert_eq!(
        property_of(result.clone(), Property::Start),
        vector(1.0, 2.0, 0.0)
    );
    assert_eq!(property_of(result, Property::End), vector(-3.0, 4.0, 5.0));
}

#[test]
fn segment_with_coincident_endpoints_is_defined() {
    let mut ctx = EvalContext::default();
    assert_eq!(
        segment(
            constant(vector(2.0, 2.0, 0.0)),
            constant(vector(2.0, 2.0, 0.0))
        )
        .evaluate(&mut ctx),
        Some(ObjectValue::Segment {
            start: DVec3::new(2.0, 2.0, 0.0),
            end: DVec3::new(2.0, 2.0, 0.0),
        })
    );
}

#[test]
fn segment_endpoints_must_be_vectors() {
    let mut ctx = EvalContext::default();
    let good = || constant(vector(1.0, 0.0, 0.0));
    for bad in [real(2.0), complex(1.0, 0.0), complex(1.0, 2.0)] {
        assert_eq!(
            segment(constant(bad.clone()), good()).evaluate(&mut ctx),
            None,
            "start = {bad:?}"
        );
        assert_eq!(
            segment(good(), constant(bad.clone())).evaluate(&mut ctx),
            None,
            "end = {bad:?}"
        );
    }
}

#[test]
fn segment_with_an_undefined_endpoint_is_undefined() {
    let mut ctx = EvalContext::default();
    let good = || constant(vector(1.0, 0.0, 0.0));
    let missing = || reference(7, Property::Position);
    let division_by_zero = || {
        vector_expr(
            binary(BinaryOp::Div, constant(real(1.0)), constant(real(0.0))),
            constant(real(0.0)),
            constant(real(0.0)),
        )
    };
    assert_eq!(segment(missing(), good()).evaluate(&mut ctx), None);
    assert_eq!(segment(good(), missing()).evaluate(&mut ctx), None);
    assert_eq!(segment(division_by_zero(), good()).evaluate(&mut ctx), None);
    assert_eq!(segment(good(), division_by_zero()).evaluate(&mut ctx), None);
}

#[test]
fn segment_between_two_referenced_points() {
    let mut ctx = ctx_with(&[
        (0, ObjectValue::Point(DVec3::new(0.0, 0.0, 0.0))),
        (1, ObjectValue::Point(DVec3::new(3.0, 4.0, 0.0))),
    ]);
    assert_eq!(
        segment(
            reference(1, Property::Position),
            reference(0, Property::Position)
        )
        .evaluate(&mut ctx),
        Some(ObjectValue::Segment {
            start: DVec3::new(3.0, 4.0, 0.0),
            end: DVec3::new(0.0, 0.0, 0.0),
        })
    );
}

#[test]
fn circle_exposes_its_center_and_radius() {
    let mut ctx = EvalContext::default();
    let result = circle(constant(vector(1.0, -1.0, 2.0)), constant(real(2.5))).evaluate(&mut ctx);
    assert_eq!(
        result,
        Some(ObjectValue::Circle {
            center: DVec3::new(1.0, -1.0, 2.0),
            radius: 2.5,
        })
    );
    assert_eq!(
        property_of(result.clone(), Property::Center),
        vector(1.0, -1.0, 2.0)
    );
    assert_eq!(property_of(result, Property::Radius), real(2.5));
}

#[test]
fn circle_with_zero_radius_is_defined() {
    let mut ctx = EvalContext::default();
    let center = || constant(vector(1.0, 1.0, 0.0));
    let expected = Some(ObjectValue::Circle {
        center: DVec3::new(1.0, 1.0, 0.0),
        radius: 0.0,
    });
    assert_eq!(
        circle(center(), constant(real(0.0))).evaluate(&mut ctx),
        expected
    );
    let from_negative_zero = circle(center(), neg(constant(real(0.0)))).evaluate(&mut ctx);
    assert_eq!(from_negative_zero, expected);
    let radius = property_of(from_negative_zero, Property::Radius);
    let Value::Real(r) = radius else {
        panic!("expected a real, got {radius:?}");
    };
    assert!(!r.is_sign_negative());
}

#[test]
fn circle_with_negative_radius_is_undefined_without_tolerance() {
    let mut ctx = EvalContext::default();
    let center = || constant(vector(0.0, 0.0, 0.0));
    for radius in [-1.0, -1e-15, -f64::MIN_POSITIVE, -5e-324] {
        assert_eq!(
            circle(center(), constant(real(radius))).evaluate(&mut ctx),
            None,
            "radius = {radius:e}"
        );
    }
}

#[test]
fn circle_accepts_a_nearly_real_complex_radius_as_a_real() {
    let mut ctx = EvalContext::default();
    let center = || constant(vector(0.0, 0.0, 0.0));
    for radius in [complex(2.0, 0.0), complex(2.0, 1e-12)] {
        let result = circle(center(), constant(radius.clone())).evaluate(&mut ctx);
        assert_eq!(
            result,
            Some(ObjectValue::Circle {
                center: DVec3::ZERO,
                radius: 2.0,
            }),
            "radius = {radius:?}"
        );
        assert_eq!(property_of(result, Property::Radius), real(2.0));
    }
}

#[test]
fn circle_rejects_a_truly_complex_or_nearly_real_negative_radius() {
    let mut ctx = EvalContext::default();
    let center = || constant(vector(0.0, 0.0, 0.0));
    assert_eq!(
        circle(center(), constant(complex(2.0, 0.5))).evaluate(&mut ctx),
        None
    );
    assert_eq!(
        circle(center(), constant(complex(-1.0, 1e-12))).evaluate(&mut ctx),
        None
    );
}

#[test]
fn circle_needs_a_vector_center_and_a_number_radius() {
    let mut ctx = EvalContext::default();
    let center = || constant(vector(0.0, 0.0, 0.0));
    let radius = || constant(real(1.0));
    assert_eq!(
        circle(center(), constant(vector(1.0, 0.0, 0.0))).evaluate(&mut ctx),
        None
    );
    assert_eq!(
        circle(constant(real(1.0)), radius()).evaluate(&mut ctx),
        None
    );
    assert_eq!(
        circle(constant(complex(1.0, 1.0)), radius()).evaluate(&mut ctx),
        None
    );
}

#[test]
fn circle_with_an_undefined_center_or_radius_is_undefined() {
    let mut ctx = EvalContext::default();
    let center = || constant(vector(0.0, 0.0, 0.0));
    let radius = || constant(real(1.0));
    let sqrt_of_negative_real = call(BuiltInFn::Sqrt, vec![constant(real(-1.0))]);
    assert_eq!(
        circle(reference(7, Property::Position), radius()).evaluate(&mut ctx),
        None
    );
    assert_eq!(
        circle(center(), reference(7, Property::Value)).evaluate(&mut ctx),
        None
    );
    assert_eq!(
        circle(center(), sqrt_of_negative_real).evaluate(&mut ctx),
        None
    );
}

#[test]
fn non_finite_endpoints_or_radius_are_undefined() {
    let mut ctx = EvalContext::default();
    let origin = || constant(vector(0.0, 0.0, 0.0));
    assert_eq!(
        segment(origin(), constant(vector(f64::NAN, 0.0, 0.0))).evaluate(&mut ctx),
        None
    );
    assert_eq!(
        circle(
            constant(vector(0.0, f64::INFINITY, 0.0)),
            constant(real(1.0))
        )
        .evaluate(&mut ctx),
        None
    );
    assert_eq!(
        circle(origin(), constant(real(f64::INFINITY))).evaluate(&mut ctx),
        None
    );
    assert_eq!(
        circle(origin(), constant(real(f64::NAN))).evaluate(&mut ctx),
        None
    );
}

#[test]
fn circle_centered_at_a_point_through_another() {
    let mut ctx = ctx_with(&[
        (0, ObjectValue::Point(DVec3::new(1.0, 1.0, 0.0))),
        (1, ObjectValue::Point(DVec3::new(4.0, 5.0, 0.0))),
    ]);
    let radius = call(
        BuiltInFn::Norm,
        vec![binary(
            BinaryOp::Sub,
            reference(1, Property::Position),
            reference(0, Property::Position),
        )],
    );
    let result = circle(reference(0, Property::Position), radius).evaluate(&mut ctx);
    assert_vector_close(property_of(result.clone(), Property::Center), 1.0, 1.0, 0.0);
    assert_real_close(property_of(result, Property::Radius), 5.0);
}

#[test]
fn circle_with_radius_a_minus_one_vanishes_below_one_instead_of_bouncing() {
    for (a, expected_radius) in [(2.0, Some(1.0)), (1.0, Some(0.0)), (0.5, None)] {
        let mut ctx = ctx_with(&[(0, ObjectValue::Number(real(a)))]);
        let radius = binary(
            BinaryOp::Sub,
            reference(0, Property::Value),
            constant(real(1.0)),
        );
        assert_eq!(
            circle(constant(vector(0.0, 0.0, 0.0)), radius).evaluate(&mut ctx),
            expected_radius.map(|radius| ObjectValue::Circle {
                center: DVec3::ZERO,
                radius,
            }),
            "a = {a}"
        );
    }
}

#[test]
fn dependents_read_the_requested_property_of_a_segment_or_circle() {
    let mut ctx = ctx_with(&[
        (
            0,
            ObjectValue::Segment {
                start: DVec3::new(1.0, 2.0, 0.0),
                end: DVec3::new(5.0, 6.0, 0.0),
            },
        ),
        (
            1,
            ObjectValue::Circle {
                center: DVec3::new(-1.0, 3.0, 0.0),
                radius: 4.0,
            },
        ),
    ]);
    assert_eq!(
        point(reference(0, Property::Start)).evaluate(&mut ctx),
        Some(ObjectValue::Point(DVec3::new(1.0, 2.0, 0.0)))
    );
    assert_eq!(
        point(reference(0, Property::End)).evaluate(&mut ctx),
        Some(ObjectValue::Point(DVec3::new(5.0, 6.0, 0.0)))
    );
    assert_eq!(
        point(reference(1, Property::Center)).evaluate(&mut ctx),
        Some(ObjectValue::Point(DVec3::new(-1.0, 3.0, 0.0)))
    );
    assert_eq!(
        number(reference(1, Property::Radius)).evaluate(&mut ctx),
        Some(ObjectValue::Number(real(4.0)))
    );
    assert_eq!(
        point(reference(1, Property::Radius)).evaluate(&mut ctx),
        None
    );
    assert_eq!(
        number(reference(0, Property::Start)).evaluate(&mut ctx),
        None
    );
    assert_eq!(
        point(reference(0, Property::Position)).evaluate(&mut ctx),
        None
    );
}

fn ids(ids: &[u64]) -> BTreeSet<ObjectId> {
    ids.iter().map(|id| ObjectId(*id)).collect()
}

#[test]
fn every_field_of_every_construction_is_a_dependency() {
    let later = || reference(9, Property::Position);
    let later_number = || reference(9, Property::Value);
    let origin = || constant(vector(0.0, 0.0, 0.0));
    let one = || constant(real(1.0));
    let cases = [
        ("point position", point(later())),
        ("number value", number(later_number())),
        ("segment start", segment(later(), origin())),
        ("segment end", segment(origin(), later())),
        ("circle center", circle(later(), one())),
        ("circle radius", circle(origin(), later_number())),
    ];
    for (field, construction) in cases {
        assert_eq!(
            construction.dependencies(),
            ids(&[9]),
            "dependency missed in {field}"
        );
    }
}

#[test]
fn constructions_from_constants_have_no_dependencies() {
    let origin = || constant(vector(0.0, 0.0, 0.0));
    let one = || constant(real(1.0));
    assert_eq!(point(origin()).dependencies(), ids(&[]));
    assert_eq!(number(one()).dependencies(), ids(&[]));
    assert_eq!(segment(origin(), origin()).dependencies(), ids(&[]));
    assert_eq!(circle(origin(), one()).dependencies(), ids(&[]));
}

#[test]
fn construction_dependencies_merge_all_fields() {
    assert_eq!(
        segment(
            reference(3, Property::Position),
            reference(9, Property::Position)
        )
        .dependencies(),
        ids(&[3, 9])
    );
    let radius = call(
        BuiltInFn::Norm,
        vec![binary(
            BinaryOp::Sub,
            reference(1, Property::Position),
            reference(0, Property::Position),
        )],
    );
    assert_eq!(
        circle(reference(0, Property::Position), radius).dependencies(),
        ids(&[0, 1])
    );
}

#[test]
fn object_shared_by_both_fields_is_counted_once() {
    let a = || reference(2, Property::Position);
    let shifted = binary(BinaryOp::Add, a(), constant(vector(1.0, 0.0, 0.0)));
    assert_eq!(segment(a(), shifted).dependencies(), ids(&[2]));
}

#[test]
fn self_reference_is_reported_as_a_dependency() {
    let a_moved_by_itself = point(binary(
        BinaryOp::Add,
        reference(0, Property::Position),
        constant(vector(0.1, 0.0, 0.0)),
    ));
    assert_eq!(a_moved_by_itself.dependencies(), ids(&[0]));
}

fn variable(name: &str) -> Expr {
    Expr::Variable(name.to_string())
}

fn graph(expression: Expr, from: Expr, to: Expr) -> Construction {
    Construction::Graph {
        variable: "x".to_string(),
        expression,
        from,
        to,
    }
}

fn curve(position: Expr, from: Expr, to: Expr) -> Construction {
    Construction::Curve {
        variable: "t".to_string(),
        position,
        from,
        to,
    }
}

fn unit_circle() -> Expr {
    vector_expr(
        call(BuiltInFn::Cos, vec![variable("t")]),
        call(BuiltInFn::Sin, vec![variable("t")]),
        constant(real(0.0)),
    )
}

fn curve_value(from: f64, to: f64, name: &str, position: Expr) -> Option<ObjectValue> {
    Some(ObjectValue::Curve(CurveShape {
        from,
        to,
        variable: name.to_string(),
        position,
    }))
}

fn graph_value(from: f64, to: f64, expression: Expr) -> Option<ObjectValue> {
    let position = vector_expr(variable("x"), expression, constant(real(0.0)));
    curve_value(from, to, "x", position)
}

fn circle_curve() -> ObjectValue {
    curve_value(0.0, 1.0, "t", unit_circle()).unwrap()
}

#[test]
fn graph_and_curve_evaluate_to_their_bounds_and_formula() {
    let mut ctx = EvalContext::default();
    let exp = call(BuiltInFn::Exp, vec![variable("x")]);
    assert_eq!(
        graph(exp.clone(), constant(real(0.0)), constant(real(10.0))).evaluate(&mut ctx),
        graph_value(0.0, 10.0, exp)
    );
    assert_eq!(
        curve(unit_circle(), constant(real(-1.0)), constant(real(6.5))).evaluate(&mut ctx),
        curve_value(-1.0, 6.5, "t", unit_circle())
    );
}

#[test]
fn bounds_can_come_from_other_objects() {
    let mut ctx = ctx_with(&[
        (0, ObjectValue::Number(real(-2.0))),
        (1, ObjectValue::Number(complex(3.0, 1e-12))),
    ]);
    assert_eq!(
        graph(
            variable("x"),
            reference(0, Property::Value),
            reference(1, Property::Value)
        )
        .evaluate(&mut ctx),
        graph_value(-2.0, 3.0, variable("x"))
    );
}

#[test]
fn bounds_must_be_increasing() {
    let mut ctx = EvalContext::default();
    for (from, to) in [(1.0, 1.0), (2.0, 1.0)] {
        assert_eq!(
            graph(variable("x"), constant(real(from)), constant(real(to))).evaluate(&mut ctx),
            None,
            "[{from}, {to}]"
        );
        assert_eq!(
            curve(unit_circle(), constant(real(from)), constant(real(to))).evaluate(&mut ctx),
            None,
            "[{from}, {to}]"
        );
    }
}

#[test]
fn bounds_must_be_real_and_defined() {
    let mut ctx = EvalContext::default();
    let one = || constant(real(1.0));
    let invalid = [
        constant(vector(1.0, 0.0, 0.0)),
        constant(complex(0.0, 1.0)),
        constant(real(f64::NAN)),
        constant(real(f64::INFINITY)),
        reference(7, Property::Value),
        call(BuiltInFn::Sqrt, vec![constant(real(-1.0))]),
    ];
    for bound in invalid {
        assert_eq!(
            graph(variable("x"), bound.clone(), one()).evaluate(&mut ctx),
            None,
            "from = {bound:?}"
        );
        assert_eq!(
            curve(unit_circle(), constant(real(0.0)), bound.clone()).evaluate(&mut ctx),
            None,
            "to = {bound:?}"
        );
    }
}

#[test]
fn graph_using_a_missing_object_is_undefined_not_empty() {
    let scaled = binary(BinaryOp::Mul, reference(5, Property::Value), variable("x"));
    let mut empty = EvalContext::default();
    assert_eq!(
        graph(scaled.clone(), constant(real(0.0)), constant(real(1.0))).evaluate(&mut empty),
        None
    );
    let mut with_a = ctx_with(&[(5, ObjectValue::Number(real(2.0)))]);
    assert_eq!(
        graph(scaled.clone(), constant(real(0.0)), constant(real(1.0))).evaluate(&mut with_a),
        graph_value(0.0, 1.0, scaled)
    );
    let moving = vector_expr(
        reference(5, Property::Value),
        variable("t"),
        constant(real(0.0)),
    );
    assert_eq!(
        curve(moving, constant(real(0.0)), constant(real(1.0))).evaluate(&mut empty),
        None
    );
}

#[test]
fn expression_is_not_evaluated_with_the_bounds() {
    let mut ctx = EvalContext::default();
    let never_defined = call(BuiltInFn::Sqrt, vec![constant(real(-1.0))]);
    assert_eq!(
        graph(
            never_defined.clone(),
            constant(real(0.0)),
            constant(real(1.0))
        )
        .evaluate(&mut ctx),
        graph_value(0.0, 1.0, never_defined)
    );
    assert_eq!(
        curve(
            constant(real(3.0)),
            constant(real(0.0)),
            constant(real(1.0))
        )
        .evaluate(&mut ctx),
        curve_value(0.0, 1.0, "t", constant(real(3.0)))
    );
}

#[test]
fn graph_and_curve_depend_on_their_expression_and_bounds_but_not_their_variable() {
    let a_times_x = binary(BinaryOp::Mul, reference(9, Property::Value), variable("x"));
    assert_eq!(
        graph(
            a_times_x,
            reference(3, Property::Value),
            reference(4, Property::Value)
        )
        .dependencies(),
        ids(&[3, 4, 9])
    );
    assert_eq!(
        graph(variable("x"), constant(real(0.0)), constant(real(1.0))).dependencies(),
        ids(&[])
    );
    let moving = vector_expr(
        reference(9, Property::Value),
        variable("t"),
        constant(real(0.0)),
    );
    assert_eq!(
        curve(
            moving,
            reference(3, Property::Value),
            reference(4, Property::Value)
        )
        .dependencies(),
        ids(&[3, 4, 9])
    );
}

fn camera(center: Expr, extent: Expr) -> Construction {
    Construction::Camera { center, extent }
}

#[test]
fn camera_exposes_its_center_and_extent() {
    let mut ctx = EvalContext::default();
    assert_eq!(
        camera(constant(vector(2.0, -1.0, 0.0)), constant(real(6.0))).evaluate(&mut ctx),
        Some(ObjectValue::Camera {
            center: DVec3::new(2.0, -1.0, 0.0),
            extent: 6.0
        })
    );
}

#[test]
fn camera_with_an_invalid_extent_is_undefined() {
    let mut ctx = EvalContext::default();
    for extent in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            camera(constant(vector(0.0, 0.0, 0.0)), constant(real(extent))).evaluate(&mut ctx),
            None,
            "extent = {extent}"
        );
    }
}

#[test]
fn camera_needs_a_point_and_a_real() {
    let mut ctx = EvalContext::default();
    let point = || constant(vector(0.0, 0.0, 0.0));
    assert_eq!(
        camera(constant(real(1.0)), constant(real(8.0))).evaluate(&mut ctx),
        None
    );
    assert_eq!(camera(point(), point()).evaluate(&mut ctx), None);
    assert_eq!(
        camera(point(), constant(complex(8.0, 1.0))).evaluate(&mut ctx),
        None
    );
}

#[test]
fn camera_depends_on_both_of_its_expressions() {
    let construction = camera(
        reference(3, Property::Position),
        reference(5, Property::Value),
    );
    assert_eq!(
        construction.dependencies(),
        BTreeSet::from([ObjectId(3), ObjectId(5)])
    );
}

#[test]
fn camera_center_and_extent_can_be_animated() {
    let mut construction = camera(constant(vector(0.0, 0.0, 0.0)), constant(real(8.0)));
    assert!(construction.property_mut(Property::Center).is_some());
    assert!(construction.property_mut(Property::Extent).is_some());
    for property in [
        Property::Value,
        Property::Position,
        Property::Start,
        Property::End,
        Property::Radius,
    ] {
        assert!(
            construction.property_mut(property).is_none(),
            "{property:?}"
        );
    }
}

fn point_on(object: u64, parameter: Expr) -> Construction {
    Construction::PointOn {
        object: ObjectId(object),
        parameter,
    }
}

fn on_segment(start: DVec3, end: DVec3) -> EvalContext {
    ctx_with(&[(1, ObjectValue::Segment { start, end })])
}

fn on_circle(center: DVec3, radius: f64) -> EvalContext {
    ctx_with(&[(1, ObjectValue::Circle { center, radius })])
}

#[test]
fn a_point_on_a_segment_goes_from_start_to_end() {
    let mut ctx = on_segment(DVec3::new(0.0, 3.0, 0.0), DVec3::new(5.0, 3.0, 0.0));
    let mut at = |t: f64| point_on(1, constant(real(t))).evaluate(&mut ctx);
    assert_eq!(at(0.5), Some(ObjectValue::Point(DVec3::new(2.5, 3.0, 0.0))));
    for step in 0..=1000 {
        let t = f64::from(step) / 1000.0;
        let position = property_of(at(t), Property::Position);
        let Value::Vector(p) = position else {
            panic!("t = {t}: {position:?}");
        };
        assert_eq!(p.y, 3.0, "t = {t}");
    }
}

#[test]
fn a_point_on_a_segment_lands_exactly_on_its_ends() {
    let start = DVec3::new(0.1, -0.7, 0.0);
    let end = DVec3::new(0.3, 0.2, 0.0);
    let mut ctx = on_segment(start, end);
    let mut at = |t: f64| point_on(1, constant(real(t))).evaluate(&mut ctx);
    assert_eq!(at(0.0), Some(ObjectValue::Point(start)));
    assert_eq!(at(1.0), Some(ObjectValue::Point(end)));
}

#[test]
fn a_parameter_beyond_the_segment_keeps_the_point_at_its_ends() {
    let start = DVec3::new(-1.0, 0.0, 0.0);
    let end = DVec3::new(2.0, 1.0, 0.0);
    let mut ctx = on_segment(start, end);
    let mut at = |t: f64| point_on(1, constant(real(t))).evaluate(&mut ctx);
    assert_eq!(at(1.37), Some(ObjectValue::Point(end)));
    assert_eq!(at(1e300), Some(ObjectValue::Point(end)));
    assert_eq!(at(-0.37), Some(ObjectValue::Point(start)));
}

#[test]
fn a_point_on_a_circle_turns_with_its_angle() {
    let mut ctx = on_circle(DVec3::new(1.0, 2.0, 0.0), 2.0);
    let mut at = |angle: f64| {
        property_of(
            point_on(1, constant(real(angle))).evaluate(&mut ctx),
            Property::Position,
        )
    };
    assert_eq!(at(0.0), vector(3.0, 2.0, 0.0));
    assert_vector_close(at(FRAC_PI_2), 1.0, 4.0, 0.0);
    assert_vector_close(at(PI), -1.0, 2.0, 0.0);
    assert_vector_close(at(-FRAC_PI_2), 1.0, 0.0, 0.0);
    assert_vector_close(at(4.0 * PI), 3.0, 2.0, 0.0);
}

#[test]
fn a_point_on_a_circle_of_radius_zero_is_its_center() {
    let center = DVec3::new(1.0, -2.0, 0.0);
    let mut ctx = on_circle(center, 0.0);
    assert_eq!(
        point_on(1, constant(real(2.0))).evaluate(&mut ctx),
        Some(ObjectValue::Point(center))
    );
}

#[test]
fn a_point_on_a_missing_or_unfit_object_is_undefined() {
    let half = || constant(real(0.5));
    assert_eq!(
        point_on(1, half()).evaluate(&mut EvalContext::default()),
        None
    );
    let unfit = [
        ObjectValue::Number(real(1.0)),
        ObjectValue::Point(DVec3::ZERO),
        ObjectValue::Camera {
            center: DVec3::ZERO,
            extent: 8.0,
        },
    ];
    for target in unfit {
        let mut ctx = ctx_with(&[(1, target.clone())]);
        assert_eq!(point_on(1, half()).evaluate(&mut ctx), None, "{target:?}");
    }
}

#[test]
fn a_parameter_that_is_not_a_finite_real_leaves_the_point_undefined() {
    let mut ctx = on_segment(DVec3::ZERO, DVec3::X);
    let parameters = [
        constant(vector(0.5, 0.0, 0.0)),
        constant(complex(0.5, 1.0)),
        constant(real(f64::NAN)),
        constant(real(f64::INFINITY)),
        reference(9, Property::Value),
    ];
    for parameter in parameters {
        assert_eq!(
            point_on(1, parameter.clone()).evaluate(&mut ctx),
            None,
            "{parameter:?}"
        );
    }
    assert_eq!(
        point_on(1, constant(complex(0.5, 0.0))).evaluate(&mut ctx),
        Some(ObjectValue::Point(DVec3::new(0.5, 0.0, 0.0)))
    );
}

#[test]
fn a_point_on_an_object_whose_position_overflows_is_undefined() {
    let mut ctx = on_circle(DVec3::new(1e308, 0.0, 0.0), 1e308);
    assert_eq!(point_on(1, constant(real(0.0))).evaluate(&mut ctx), None);
}

#[test]
fn a_point_on_an_object_depends_on_it_and_on_its_parameter() {
    let construction = point_on(1, reference(4, Property::Value));
    assert_eq!(
        construction.dependencies(),
        [ObjectId(1), ObjectId(4)].into_iter().collect()
    );
    let parameter = neg(neg(constant(real(0.5))));
    assert_eq!(point_on(1, parameter.clone()).depth(), parameter.depth());
}

#[test]
fn only_the_parameter_of_a_point_on_an_object_can_be_animated() {
    let mut construction = point_on(1, constant(real(0.5)));
    for property in all_properties() {
        assert_eq!(
            construction.property_mut(property).is_some(),
            property == Property::Parameter,
            "{property:?}"
        );
    }
}

#[test]
fn only_a_point_with_a_constant_vector_position_is_free() {
    assert_eq!(
        point(constant(vector(1.0, 2.0, 0.0))).free_position(),
        Some(DVec3::new(1.0, 2.0, 0.0))
    );
    assert_eq!(
        point(reference(0, Property::Position)).free_position(),
        None
    );
    assert_eq!(point(constant(real(1.0))).free_position(), None);
    assert_eq!(number(constant(real(1.0))).free_position(), None);
    assert_eq!(
        segment(
            constant(vector(0.0, 0.0, 0.0)),
            constant(vector(1.0, 0.0, 0.0))
        )
        .free_position(),
        None
    );
}

fn on_graph(from: f64, to: f64, expression: Expr) -> EvalContext {
    ctx_with(&[(1, graph_value(from, to, expression).unwrap())])
}

fn squared_x() -> Expr {
    binary(BinaryOp::Pow, variable("x"), constant(real(2.0)))
}

#[test]
fn a_point_on_a_graph_sits_at_x_and_f_of_x() {
    let mut ctx = on_graph(0.0, 2.0, squared_x());
    assert_eq!(
        point_on(1, constant(real(1.5))).evaluate(&mut ctx),
        Some(ObjectValue::Point(DVec3::new(1.5, 2.25, 0.0)))
    );
}

#[test]
fn a_parameter_beyond_the_graph_keeps_the_point_at_its_ends() {
    let mut ctx = on_graph(0.0, 2.0, squared_x());
    let mut at = |x: f64| point_on(1, constant(real(x))).evaluate(&mut ctx);
    let end = Some(ObjectValue::Point(DVec3::new(2.0, 4.0, 0.0)));
    assert_eq!(at(5.0), end);
    assert_eq!(at(1e300), end);
    assert_eq!(at(-1.0), Some(ObjectValue::Point(DVec3::ZERO)));
}

#[test]
fn a_point_on_a_curve_follows_its_parameter() {
    let mut ctx = ctx_with(&[(1, curve_value(0.0, 2.0 * PI, "t", unit_circle()).unwrap())]);
    let value = point_on(1, constant(real(FRAC_PI_2))).evaluate(&mut ctx);
    assert_vector_close(property_of(value, Property::Position), 0.0, 1.0, 0.0);
}

#[test]
fn a_point_where_the_formula_is_undefined_is_undefined() {
    let root = call(BuiltInFn::Sqrt, vec![variable("x")]);
    let mut ctx = on_graph(-1.0, 1.0, root);
    let mut at = |x: f64| point_on(1, constant(real(x))).evaluate(&mut ctx);
    assert_eq!(
        at(0.25),
        Some(ObjectValue::Point(DVec3::new(0.25, 0.5, 0.0)))
    );
    assert_eq!(at(-0.5), None);
    assert_eq!(at(f64::NAN), None);
}

#[test]
fn a_point_on_a_graph_reads_the_objects_its_formula_uses() {
    let a_times_x = binary(BinaryOp::Mul, reference(5, Property::Value), variable("x"));
    let mut ctx = ctx_with(&[
        (5, ObjectValue::Number(real(3.0))),
        (1, graph_value(0.0, 2.0, a_times_x).unwrap()),
    ]);
    assert_eq!(
        point_on(1, constant(real(2.0))).evaluate(&mut ctx),
        Some(ObjectValue::Point(DVec3::new(2.0, 6.0, 0.0)))
    );
}

#[test]
fn a_point_on_a_curve_leaves_the_variables_as_it_found_them() {
    let mut ctx = on_graph(0.0, 2.0, variable("x"));
    ctx.variables.push(("x".to_string(), real(100.0)));
    assert_eq!(
        point_on(1, constant(real(1.0))).evaluate(&mut ctx),
        Some(ObjectValue::Point(DVec3::new(1.0, 1.0, 0.0)))
    );
    assert_eq!(ctx.variables, vec![("x".to_string(), real(100.0))]);
}

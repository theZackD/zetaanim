use super::*;
use crate::{
    Animation, BinaryOp, BuiltInFn, Callee, CanvasFormat, Expr, LineStyle, MathConstant, Property,
    Step, UnaryOp, Value,
};
use glam::DVec3;
use num_complex::Complex;
use std::{f64::consts::TAU, thread};
use zl_math::Easing;
use zl_primitives::Color;

const GOLDEN: &str = include_str!("golden.zl");
const GOLDEN_V1: &str = include_str!("golden_v1.zl");
const RICH: &str = include_str!("rich.zl");
const RICH_V1: &str = include_str!("rich_v1.zl");
const SMALL_STACK: usize = 2 * 1024 * 1024;

fn object(name: &str, construction: Construction) -> Object {
    Object {
        name: name.to_string(),
        origin: Origin::Script,
        construction,
        style: ObjectStyle::default(),
    }
}

fn number(name: &str, value: Expr) -> Object {
    object(name, Construction::Number { value })
}

fn real(x: f64) -> Expr {
    Expr::Constant(Value::Real(x))
}

fn reference(id: ObjectId, property: Property) -> Expr {
    Expr::Reference {
        object: id,
        property,
    }
}

fn variable(name: &str) -> Expr {
    Expr::Variable(name.to_string())
}

fn call(function: BuiltInFn, arg: Expr) -> Expr {
    Expr::Call {
        callee: Callee::BuiltIn(function),
        args: vec![arg],
    }
}

fn neg(arg: Expr) -> Expr {
    Expr::Unary {
        op: UnaryOp::Neg,
        arg: Box::new(arg),
    }
}

fn plus_time(left: Expr) -> Expr {
    Expr::Binary {
        op: BinaryOp::Add,
        left: Box::new(left),
        right: Box::new(Expr::Time),
    }
}

fn sine(arg: Expr) -> Expr {
    call(BuiltInFn::Sin, arg)
}

fn on_x_axis(x: Expr) -> Expr {
    Expr::Vector {
        x: Box::new(x),
        y: Box::new(real(0.0)),
        z: Box::new(real(0.0)),
    }
}

fn chain(depth: usize, wrap: fn(Expr) -> Expr) -> Expr {
    let mut expr = Expr::Time;
    for _ in 1..depth {
        expr = wrap(expr);
    }
    expr
}

fn color(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b, a: 255 }
}

fn animation(target: ObjectId, to: Value, easing: Easing) -> Animation {
    Animation {
        object: target,
        property: Property::Value,
        to,
        duration: 2.0,
        delay: 0.5,
        easing,
    }
}

fn rich_scene() -> Scene {
    let mut scene = Scene::new();
    let alpha = scene.add(number("alpha", real(0.5)));
    let center = scene.add(Object {
        name: "O".to_string(),
        origin: Origin::Mouse,
        construction: Construction::Point {
            position: Expr::Constant(Value::Vector(DVec3::new(1.0, -2.0, 0.0))),
        },
        style: ObjectStyle {
            color: Some(color(200, 30, 30)),
            width: 3.0,
            line: LineStyle::Dashed,
            fill: Some(color(250, 240, 200)),
            point_radius: 6.0,
        },
    });
    let moving = scene.add(object(
        "A",
        Construction::Point {
            position: Expr::Vector {
                x: Box::new(sine(reference(alpha, Property::Value))),
                y: Box::new(Expr::Binary {
                    op: BinaryOp::Pow,
                    left: Box::new(Expr::Time),
                    right: Box::new(real(2.0)),
                }),
                z: Box::new(real(0.0)),
            },
        },
    ));
    scene.add(object(
        "OA",
        Construction::Segment {
            start: reference(center, Property::Position),
            end: reference(moving, Property::Position),
        },
    ));
    scene.add(object(
        "C",
        Construction::Circle {
            center: reference(center, Property::Position),
            radius: Expr::Constant(Value::Complex(Complex::new(2.0, 0.0))),
        },
    ));
    scene.add(object(
        "f",
        Construction::Graph {
            variable: "x".to_string(),
            expression: call(BuiltInFn::Sqrt, variable("x")),
            from: real(0.0),
            to: real(4.0),
        },
    ));
    scene.add(object(
        "spiral",
        Construction::Curve {
            variable: "t".to_string(),
            position: Expr::Vector {
                x: Box::new(variable("t")),
                y: Box::new(neg(variable("t"))),
                z: Box::new(real(0.0)),
            },
            from: real(-1.0),
            to: real(1.0),
        },
    ));
    scene.add(number(
        "g",
        Expr::Call {
            callee: Callee::User(alpha),
            args: vec![real(1.0), Expr::Time],
        },
    ));
    scene.canvas = Canvas {
        format: CanvasFormat::Square,
        background: color(10, 20, 30),
        foreground: color(240, 240, 240),
    };
    let camera = scene.add(object(
        "camera",
        Construction::Camera {
            center: Expr::Constant(Value::Vector(DVec3::new(1.5, -0.5, 0.0))),
            extent: real(6.0),
        },
    ));
    scene.set_active_camera(Some(camera));
    scene.add_step(Step {
        animations: vec![
            Animation {
                property: Property::Extent,
                ..animation(camera, Value::Real(4.0), Easing::Smooth)
            },
            animation(alpha, Value::Real(TAU), Easing::Wiggle { wiggles: 3.0 }),
            Animation {
                property: Property::Position,
                ..animation(
                    center,
                    Value::Vector(DVec3::new(0.0, 1.0, 0.0)),
                    Easing::ThereAndBackPause { pause_ratio: 0.25 },
                )
            },
        ],
        pause: 1.0,
    });
    scene.add_step(Step {
        animations: Vec::new(),
        pause: 0.5,
    });
    scene
}

fn golden_scene() -> Scene {
    let mut scene = Scene::new();
    let alpha = scene.add(number("alpha", real(0.0)));
    scene.add(Object {
        name: "A".to_string(),
        origin: Origin::Mouse,
        construction: Construction::Point {
            position: Expr::Vector {
                x: Box::new(call(BuiltInFn::Cos, reference(alpha, Property::Value))),
                y: Box::new(call(BuiltInFn::Sin, reference(alpha, Property::Value))),
                z: Box::new(real(0.0)),
            },
        },
        style: ObjectStyle {
            color: Some(color(200, 30, 30)),
            ..ObjectStyle::default()
        },
    });
    scene.add_step(Step {
        animations: vec![Animation {
            delay: 0.0,
            ..animation(alpha, Value::Real(3.0), Easing::Smooth)
        }],
        pause: 0.5,
    });
    scene
}

fn entry(id: u64, name: &str, construction: Construction) -> ObjectEntry {
    ObjectEntry {
        id: ObjectId(id),
        name: name.to_string(),
        origin: Origin::Script,
        construction,
        style: ObjectStyle::default(),
    }
}

fn constant_entry(id: u64) -> ObjectEntry {
    entry(id, "a", Construction::Number { value: real(1.0) })
}

fn timeline_targeting(target: u64) -> Timeline {
    Timeline {
        steps: vec![Step {
            animations: vec![animation(
                ObjectId(target),
                Value::Real(1.0),
                Easing::Linear,
            )],
            pause: 0.0,
        }],
    }
}

fn file_text(next_id: u64, objects: Vec<ObjectEntry>, timeline: Timeline) -> String {
    camera_file_text(next_id, objects, timeline, None)
}

fn camera_file_text(
    next_id: u64,
    objects: Vec<ObjectEntry>,
    timeline: Timeline,
    active_camera: Option<u64>,
) -> String {
    versioned_file_text(FORMAT_VERSION, next_id, objects, timeline, active_camera)
}

fn versioned_file_text(
    version: u32,
    next_id: u64,
    objects: Vec<ObjectEntry>,
    timeline: Timeline,
    active_camera: Option<u64>,
) -> String {
    let file = SceneFile {
        version,
        next_id,
        canvas: Canvas::default(),
        active_camera: active_camera.map(ObjectId),
        objects,
        timeline,
    };
    ron::Options::default()
        .without_recursion_limit()
        .to_string_pretty(&file, ron::ser::PrettyConfig::default())
        .expect("test files are always serializable")
}

fn error_of(result: io::Result<Scene>, kind: ErrorKind) -> String {
    let error = result.expect_err("the file should be refused");
    assert_eq!(error.kind(), kind, "unexpected error: {error}");
    error.to_string()
}

fn on_small_stack(test: fn()) {
    let handle = thread::Builder::new()
        .stack_size(SMALL_STACK)
        .spawn(test)
        .expect("the test thread should start");
    if let Err(panic) = handle.join() {
        std::panic::resume_unwind(panic);
    }
}

fn temp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("zl-scene-{}-{name}", std::process::id()))
}

fn part_of(path: &Path) -> PathBuf {
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    PathBuf::from(part)
}

#[test]
fn round_trip_gives_back_the_same_scene() {
    let scene = rich_scene();
    let text = scene.to_zl().unwrap();
    assert_eq!(Scene::from_zl(&text).unwrap(), scene);
}

#[test]
fn math_constants_and_coordinate_functions_survive_a_round_trip() {
    let mut scene = Scene::new();
    let p = scene.add(number("p", Expr::MathConstant(MathConstant::Pi)));
    scene.add(number(
        "q",
        Expr::Binary {
            op: BinaryOp::Add,
            left: Box::new(call(BuiltInFn::X, reference(p, Property::Value))),
            right: Box::new(Expr::MathConstant(MathConstant::I)),
        },
    ));
    let text = scene.to_zl().unwrap();
    assert_eq!(Scene::from_zl(&text).unwrap(), scene);
}

#[test]
fn round_trip_with_non_finite_numbers_keeps_the_text_identical() {
    let mut scene = rich_scene();
    scene.add(number("nan", real(f64::NAN)));
    scene.add(number("infinity", real(f64::INFINITY)));
    scene.add(number("minus_infinity", real(f64::NEG_INFINITY)));
    let text = scene.to_zl().unwrap();
    assert_eq!(Scene::from_zl(&text).unwrap().to_zl().unwrap(), text);
}

#[test]
fn special_numbers_survive_bit_for_bit() {
    let values = [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        -0.0,
        0.1,
        1e300,
        5e-324,
    ];
    let mut scene = Scene::new();
    for (i, &x) in values.iter().enumerate() {
        scene.add(number(&format!("n{i}"), real(x)));
    }
    let loaded = Scene::from_zl(&scene.to_zl().unwrap()).unwrap();
    for (object, &expected) in loaded.objects.values().zip(values.iter()) {
        let Construction::Number {
            value: Expr::Constant(Value::Real(x)),
        } = &object.construction
        else {
            panic!("unexpected construction: {:?}", object.construction);
        };
        assert_eq!(
            x.to_bits(),
            expected.to_bits(),
            "{} changed: {x} instead of {expected}",
            object.name
        );
    }
}

#[test]
fn empty_scene_round_trip_keeps_next_id_at_zero() {
    let loaded = Scene::from_zl(&Scene::new().to_zl().unwrap()).unwrap();
    assert_eq!(loaded.next_id, 0);
    assert_eq!(loaded, Scene::new());
}

fn segment_and_points_text(version: u32) -> String {
    let segment = Construction::Segment {
        start: reference(ObjectId(1), Property::Position),
        end: reference(ObjectId(2), Property::Position),
    };
    let point = |x: f64| Construction::Point {
        position: Expr::Constant(Value::Vector(DVec3::new(x, 0.0, 0.0))),
    };
    let entries = vec![
        entry(0, "s", segment),
        entry(1, "A", point(0.0)),
        entry(2, "B", point(1.0)),
        constant_entry(3),
    ];
    versioned_file_text(version, 4, entries, Timeline::default(), None)
}

fn ids(list: &[u64]) -> Vec<ObjectId> {
    list.iter().copied().map(ObjectId).collect()
}

#[test]
fn a_version_0_file_puts_points_above_segments() {
    let scene = Scene::from_zl(&segment_and_points_text(0)).unwrap();
    assert_eq!(scene.order, ids(&[3, 0, 1, 2]));
    scene.assert_order_matches_objects();
}

#[test]
fn a_version_1_file_is_drawn_in_the_order_of_its_objects() {
    let scene = Scene::from_zl(&segment_and_points_text(1)).unwrap();
    assert_eq!(scene.order, ids(&[0, 1, 2, 3]));
    scene.assert_order_matches_objects();
}

#[test]
fn objects_are_written_in_the_draw_order() {
    let mut scene = Scene::from_zl(&segment_and_points_text(0)).unwrap();
    scene
        .apply(crate::Command::MoveObject {
            id: ObjectId(0),
            index: 3,
        })
        .unwrap();
    let text = scene.to_zl().unwrap();
    let positions: Vec<usize> = ["\"s\"", "\"A\"", "\"B\"", "\"a\""]
        .iter()
        .map(|name| text.find(&format!("name: {name}")).unwrap())
        .collect();
    assert!(positions[3] < positions[1]);
    assert!(positions[1] < positions[2]);
    assert!(positions[2] < positions[0]);
    assert_eq!(Scene::from_zl(&text).unwrap(), scene);
}

#[test]
fn written_text_matches_the_golden_file() {
    assert_eq!(golden_scene().to_zl().unwrap(), GOLDEN_V1.trim_end());
}

#[test]
fn version_0_golden_files_are_rewritten_in_version_1() {
    let golden = Scene::from_zl(GOLDEN).unwrap();
    assert_eq!(golden.to_zl().unwrap(), GOLDEN_V1.trim_end());
    let rich = Scene::from_zl(RICH).unwrap();
    assert_eq!(rich.to_zl().unwrap(), RICH_V1.trim_end());
}

#[test]
fn golden_files_are_read_as_the_expected_scene() {
    assert_eq!(Scene::from_zl(GOLDEN).unwrap(), golden_scene());
    assert_eq!(Scene::from_zl(GOLDEN_V1).unwrap(), golden_scene());
}

#[test]
fn every_construction_and_expression_matches_the_rich_golden_file() {
    assert_eq!(rich_scene().to_zl().unwrap(), RICH_V1.trim_end());
    assert_eq!(Scene::from_zl(RICH).unwrap(), rich_scene());
    assert_eq!(Scene::from_zl(RICH_V1).unwrap(), rich_scene());
}

fn assert_names<T: Serialize>(pairs: &[(T, &str)]) {
    for (value, name) in pairs {
        assert_eq!(
            ron::to_string(value).unwrap(),
            *name,
            "a name written in .zl files changed"
        );
    }
}

#[test]
fn builtin_function_names_are_frozen() {
    use BuiltInFn::*;
    assert_names(&[
        (Sin, "Sin"),
        (Cos, "Cos"),
        (Tan, "Tan"),
        (Sqrt, "Sqrt"),
        (Exp, "Exp"),
        (Ln, "Ln"),
        (Abs, "Abs"),
        (Asin, "Asin"),
        (Acos, "Acos"),
        (Atan, "Atan"),
        (Atan2, "Atan2"),
        (Sinh, "Sinh"),
        (Cosh, "Cosh"),
        (Tanh, "Tanh"),
        (Log10, "Log10"),
        (Log, "Log"),
        (Cbrt, "Cbrt"),
        (NthRoot, "NthRoot"),
        (Re, "Re"),
        (Im, "Im"),
        (Arg, "Arg"),
        (Conj, "Conj"),
        (ToComplex, "ToComplex"),
        (ToPoint, "ToPoint"),
        (Dot, "Dot"),
        (Cross, "Cross"),
        (Norm, "Norm"),
        (Floor, "Floor"),
        (Ceil, "Ceil"),
        (Round, "Round"),
        (Sign, "Sign"),
        (Min, "Min"),
        (Max, "Max"),
        (Chop, "Chop"),
        (Factorial, "Factorial"),
        (Mod, "Mod"),
        (Binomial, "Binomial"),
    ]);
}

#[test]
fn easing_names_are_frozen() {
    use Easing::*;
    assert_names(&[
        (Linear, "Linear"),
        (Smooth, "Smooth"),
        (InSine, "InSine"),
        (OutSine, "OutSine"),
        (InOutSine, "InOutSine"),
        (InQuad, "InQuad"),
        (OutQuad, "OutQuad"),
        (InOutQuad, "InOutQuad"),
        (InCubic, "InCubic"),
        (OutCubic, "OutCubic"),
        (InOutCubic, "InOutCubic"),
        (InExpo, "InExpo"),
        (OutExpo, "OutExpo"),
        (InOutExpo, "InOutExpo"),
        (InBack, "InBack"),
        (OutBack, "OutBack"),
        (InOutBack, "InOutBack"),
        (InElastic, "InElastic"),
        (OutElastic, "OutElastic"),
        (InOutElastic, "InOutElastic"),
        (InBounce, "InBounce"),
        (OutBounce, "OutBounce"),
        (InOutBounce, "InOutBounce"),
        (ThereAndBack, "ThereAndBack"),
        (
            ThereAndBackPause { pause_ratio: 0.25 },
            "ThereAndBackPause(pause_ratio:0.25)",
        ),
        (RushInto, "RushInto"),
        (RushFrom, "RushFrom"),
        (DoubleSmooth, "DoubleSmooth"),
        (Wiggle { wiggles: 2.0 }, "Wiggle(wiggles:2.0)"),
        (Lingering, "Lingering"),
    ]);
}

#[test]
fn small_enum_names_are_frozen() {
    assert_names(&[
        (Property::Value, "Value"),
        (Property::Position, "Position"),
        (Property::Start, "Start"),
        (Property::End, "End"),
        (Property::Center, "Center"),
        (Property::Radius, "Radius"),
        (Property::Extent, "Extent"),
    ]);
    assert_names(&[
        (BinaryOp::Add, "Add"),
        (BinaryOp::Sub, "Sub"),
        (BinaryOp::Mul, "Mul"),
        (BinaryOp::Div, "Div"),
        (BinaryOp::Pow, "Pow"),
    ]);
    assert_names(&[(UnaryOp::Neg, "Neg")]);
    assert_names(&[
        (CanvasFormat::Landscape, "Landscape"),
        (CanvasFormat::Portrait, "Portrait"),
        (CanvasFormat::Classic, "Classic"),
        (CanvasFormat::Square, "Square"),
    ]);
    assert_names(&[
        (LineStyle::Solid, "Solid"),
        (LineStyle::Dashed, "Dashed"),
        (LineStyle::Dotted, "Dotted"),
    ]);
    assert_names(&[(Origin::Mouse, "Mouse"), (Origin::Script, "Script")]);
}

#[test]
fn written_text_starts_with_the_format_version() {
    let text = Scene::new().to_zl().unwrap();
    assert!(text.starts_with(&format!("(\n    version: {FORMAT_VERSION},\n")));
}

#[test]
fn newer_format_is_refused_before_its_unknown_fields() {
    let text = format!(
        "(\n    version: {},\n    music: \"theme.mp3\",\n)",
        FORMAT_VERSION + 1
    );
    let message = error_of(Scene::from_zl(&text), ErrorKind::Unsupported).to_lowercase();
    assert!(
        message.contains(&format!("format {}", FORMAT_VERSION + 1)),
        "the file format is missing: {message}"
    );
    assert!(
        message.contains(&format!("format {FORMAT_VERSION}")),
        "the supported format is missing: {message}"
    );
}

#[test]
fn unknown_field_is_refused_with_its_line() {
    let text = Scene::new().to_zl().unwrap().replacen(
        "    next_id:",
        "    music: \"theme.mp3\",\n    next_id:",
        1,
    );
    let message = error_of(Scene::from_zl(&text), ErrorKind::InvalidData);
    assert!(message.contains("music"), "the field is missing: {message}");
    assert!(message.starts_with("3:"), "the line is missing: {message}");
}

#[test]
fn unknown_field_inside_an_object_is_refused() {
    let text = golden_scene().to_zl().unwrap().replacen(
        "point_radius: 8.0,",
        "point_radius: 8.0,\n                glow: true,",
        1,
    );
    let message = error_of(Scene::from_zl(&text), ErrorKind::InvalidData);
    assert!(message.contains("glow"), "the field is missing: {message}");
}

#[test]
fn missing_version_is_refused() {
    let message = error_of(
        Scene::from_zl("(\n    next_id: 0,\n)"),
        ErrorKind::InvalidData,
    );
    assert!(
        message.contains("version"),
        "the field is missing: {message}"
    );
}

#[test]
fn text_that_is_not_a_scene_is_refused() {
    error_of(Scene::from_zl("hello"), ErrorKind::InvalidData);
    error_of(Scene::from_zl(""), ErrorKind::InvalidData);
}

#[test]
fn duplicate_ids_are_refused() {
    let text = file_text(
        2,
        vec![constant_entry(0), constant_entry(0)],
        Timeline::default(),
    );
    error_of(Scene::from_zl(&text), ErrorKind::InvalidData);
}

#[test]
fn id_limit_is_two_to_the_53() {
    assert_eq!(ID_LIMIT, 9_007_199_254_740_992);
    assert_eq!(ID_LIMIT as f64 as u64, ID_LIMIT);
    assert_ne!((ID_LIMIT + 1) as f64 as u64, ID_LIMIT + 1);
}

#[test]
fn largest_allowed_id_raises_next_id_to_the_limit() {
    let text = file_text(0, vec![constant_entry(ID_LIMIT - 1)], Timeline::default());
    assert_eq!(Scene::from_zl(&text).unwrap().next_id, ID_LIMIT);
}

#[test]
fn object_id_at_the_limit_is_refused() {
    let text = file_text(0, vec![constant_entry(ID_LIMIT)], Timeline::default());
    error_of(Scene::from_zl(&text), ErrorKind::InvalidData);
}

#[test]
fn object_id_u64_max_is_refused() {
    let text = file_text(0, vec![constant_entry(u64::MAX)], Timeline::default());
    error_of(Scene::from_zl(&text), ErrorKind::InvalidData);
}

#[test]
fn referenced_id_at_the_limit_is_refused() {
    let construction = Construction::Number {
        value: reference(ObjectId(ID_LIMIT), Property::Value),
    };
    let text = file_text(1, vec![entry(0, "a", construction)], Timeline::default());
    error_of(Scene::from_zl(&text), ErrorKind::InvalidData);
}

#[test]
fn animation_target_at_the_limit_is_refused() {
    let text = file_text(1, vec![constant_entry(0)], timeline_targeting(ID_LIMIT));
    error_of(Scene::from_zl(&text), ErrorKind::InvalidData);
}

#[test]
fn next_id_at_the_limit_is_accepted() {
    let text = file_text(ID_LIMIT, Vec::new(), Timeline::default());
    assert_eq!(Scene::from_zl(&text).unwrap().next_id, ID_LIMIT);
}

#[test]
fn next_id_above_the_limit_is_refused_even_without_objects() {
    for next_id in [ID_LIMIT + 1, u64::MAX] {
        let text = file_text(next_id, Vec::new(), Timeline::default());
        error_of(Scene::from_zl(&text), ErrorKind::InvalidData);
    }
}

#[test]
fn object_added_at_the_limit_is_not_written() {
    let text = file_text(0, vec![constant_entry(ID_LIMIT - 1)], Timeline::default());
    let mut scene = Scene::from_zl(&text).unwrap();
    assert_eq!(scene.add(number("b", real(2.0))), ObjectId(ID_LIMIT));
    let error = scene
        .to_zl()
        .expect_err("an unreadable file must not be written");
    assert_eq!(error.kind(), ErrorKind::InvalidData);
}

#[test]
fn next_id_above_the_limit_is_not_written() {
    let mut scene = Scene::new();
    scene.next_id = ID_LIMIT + 1;
    let error = scene
        .to_zl()
        .expect_err("an unreadable file must not be written");
    assert_eq!(error.kind(), ErrorKind::InvalidData);
}

#[test]
fn next_id_is_raised_above_present_ids() {
    let text = file_text(
        0,
        vec![constant_entry(0), constant_entry(1)],
        Timeline::default(),
    );
    let mut scene = Scene::from_zl(&text).unwrap();
    assert_eq!(scene.next_id, 2);
    let added = scene.add(number("b", real(2.0)));
    assert_eq!(added, ObjectId(2));
    assert_eq!(scene.objects.len(), 3);
}

#[test]
fn next_id_is_raised_above_an_orphan_reference() {
    let construction = Construction::Number {
        value: reference(ObjectId(7), Property::Value),
    };
    let text = file_text(1, vec![entry(0, "a", construction)], Timeline::default());
    assert_eq!(Scene::from_zl(&text).unwrap().next_id, 8);
}

#[test]
fn next_id_is_raised_above_a_user_function() {
    let construction = Construction::Number {
        value: Expr::Call {
            callee: Callee::User(ObjectId(9)),
            args: vec![real(1.0)],
        },
    };
    let text = file_text(1, vec![entry(0, "a", construction)], Timeline::default());
    assert_eq!(Scene::from_zl(&text).unwrap().next_id, 10);
}

#[test]
fn next_id_is_raised_above_an_animation_target() {
    let text = file_text(1, vec![constant_entry(0)], timeline_targeting(5));
    assert_eq!(Scene::from_zl(&text).unwrap().next_id, 6);
}

#[test]
fn larger_next_id_is_kept() {
    let text = file_text(10, vec![constant_entry(0)], Timeline::default());
    assert_eq!(Scene::from_zl(&text).unwrap().next_id, 10);
}

#[test]
fn active_camera_counts_as_a_referenced_id() {
    let text = camera_file_text(1, vec![constant_entry(0)], Timeline::default(), Some(7));
    let scene = Scene::from_zl(&text).unwrap();
    assert_eq!(scene.active_camera(), Some(ObjectId(7)));
    assert_eq!(scene.next_id, 8);
}

#[test]
fn active_camera_at_the_limit_is_refused() {
    let text = camera_file_text(
        1,
        vec![constant_entry(0)],
        Timeline::default(),
        Some(ID_LIMIT),
    );
    error_of(Scene::from_zl(&text), ErrorKind::InvalidData);
}

#[test]
fn active_camera_is_written_and_read() {
    let mut scene = Scene::new();
    let camera = scene.add(object(
        "camera",
        Construction::Camera {
            center: reference(ObjectId(0), Property::Position),
            extent: real(4.0),
        },
    ));
    scene.set_active_camera(Some(camera));
    let text = scene.to_zl().unwrap();
    assert!(text.contains("active_camera: Some(0)"), "{text}");
    assert_eq!(Scene::from_zl(&text).unwrap(), scene);
}

#[test]
fn chain_has_the_requested_depth() {
    for wrap in [neg, plus_time, sine, on_x_axis] {
        assert_eq!(chain(MAX_EXPR_DEPTH, wrap).depth(), MAX_EXPR_DEPTH);
    }
}

#[test]
fn deepest_allowed_expressions_are_written_and_read() {
    on_small_stack(|| {
        for wrap in [neg, plus_time, sine, on_x_axis] {
            let mut scene = Scene::new();
            scene.add(number("deep", chain(MAX_EXPR_DEPTH, wrap)));
            let text = scene.to_zl().unwrap();
            assert_eq!(Scene::from_zl(&text).unwrap(), scene);
        }
    });
}

#[test]
fn deepest_allowed_graph_bounds_are_written_and_read() {
    on_small_stack(|| {
        let mut scene = Scene::new();
        scene.add(object(
            "f",
            Construction::Graph {
                variable: "x".to_string(),
                expression: variable("x"),
                from: real(0.0),
                to: chain(MAX_EXPR_DEPTH, sine),
            },
        ));
        let text = scene.to_zl().unwrap();
        assert_eq!(Scene::from_zl(&text).unwrap(), scene);
    });
}

#[test]
fn too_deep_expression_is_not_written() {
    let mut scene = Scene::new();
    scene.add(number("deep", chain(MAX_EXPR_DEPTH + 1, neg)));
    let error = scene.to_zl().expect_err("the scene should be refused");
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert!(
        error.to_string().contains("deep"),
        "the object name is missing: {error}"
    );
    assert_depth_message(&error.to_string());
}

#[test]
fn too_deep_expression_is_not_read() {
    on_small_stack(|| {
        let construction = Construction::Number {
            value: chain(MAX_EXPR_DEPTH + 1, plus_time),
        };
        let text = file_text(1, vec![entry(0, "deep", construction)], Timeline::default());
        let message = error_of(Scene::from_zl(&text), ErrorKind::InvalidData);
        assert!(
            message.contains("deep"),
            "the object name is missing: {message}"
        );
        assert_depth_message(&message);
    });
}

fn negations_file(levels: usize) -> String {
    deep_file("Unary(op: Neg, arg: ", ")", levels)
}

fn sines_file(levels: usize) -> String {
    deep_file("Call(callee: BuiltIn(Sin), args: [", "])", levels)
}

fn deep_file(open: &str, close: &str, levels: usize) -> String {
    let mut scene = Scene::new();
    scene.add(number("deep", Expr::Time));
    let deep = format!("{}Time{}", open.repeat(levels), close.repeat(levels));
    scene
        .to_zl()
        .unwrap()
        .replacen("value: Time", &format!("value: {deep}"), 1)
}

fn assert_depth_message(message: &str) {
    assert!(
        message.contains(&format!("Depth can't be larger than {MAX_EXPR_DEPTH}")),
        "the depth limit is missing: {message}"
    );
    assert!(
        !message.contains("recursion_limit"),
        "ron's internal advice leaked: {message}"
    );
}

#[test]
fn file_beyond_ron_limit_gives_the_depth_message_with_its_position() {
    on_small_stack(|| {
        for text in [negations_file(120), sines_file(80)] {
            let line = 1 + text
                .lines()
                .position(|line| line.contains("value: "))
                .expect("the deep expression is in the file");
            let message = error_of(Scene::from_zl(&text), ErrorKind::InvalidData);
            assert_depth_message(&message);
            assert!(
                message.starts_with(&format!("{line}:")),
                "line {line} is missing: {message}"
            );
        }
    });
}

#[test]
fn absurdly_deep_file_is_refused_without_crashing() {
    on_small_stack(|| {
        for text in [negations_file(100_000), sines_file(100_000)] {
            let message = error_of(Scene::from_zl(&text), ErrorKind::InvalidData);
            assert_depth_message(&message);
        }
    });
}

#[test]
fn save_then_load_gives_back_the_same_scene() {
    let path = temp_path("round-trip.zl");
    let scene = rich_scene();
    scene.save(&path).unwrap();
    let loaded = Scene::load(&path);
    let part_left = part_of(&path).exists();
    let _ = fs::remove_file(&path);
    assert_eq!(loaded.unwrap(), scene);
    assert!(!part_left, "the .part file was left behind");
}

#[test]
fn save_replaces_the_previous_file() {
    let path = temp_path("replace.zl");
    rich_scene().save(&path).unwrap();
    Scene::new().save(&path).unwrap();
    let loaded = Scene::load(&path);
    let _ = fs::remove_file(&path);
    assert_eq!(loaded.unwrap(), Scene::new());
}

#[test]
fn too_deep_scene_keeps_the_previous_file() {
    let path = temp_path("keep.zl");
    rich_scene().save(&path).unwrap();
    let mut deep = Scene::new();
    deep.add(number("deep", chain(MAX_EXPR_DEPTH + 1, neg)));
    let error = deep.save(&path).expect_err("the scene should be refused");
    let loaded = Scene::load(&path);
    let part_left = part_of(&path).exists();
    let _ = fs::remove_file(&path);
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert_eq!(loaded.unwrap(), rich_scene());
    assert!(!part_left, "the .part file was left behind");
}

#[test]
fn failed_replace_leaves_no_part_file() {
    let path = temp_path("occupied.zl");
    fs::create_dir_all(path.join("inside")).unwrap();
    let error = rich_scene()
        .save(&path)
        .expect_err("a directory cannot be replaced by a file");
    let part_left = part_of(&path).exists();
    let directory_kept = path.join("inside").is_dir();
    let _ = fs::remove_file(part_of(&path));
    let _ = fs::remove_dir_all(&path);
    assert!(
        error.to_string().contains(&path.display().to_string()),
        "the path is missing: {error}"
    );
    assert!(!part_left, "the .part file was left behind");
    assert!(directory_kept, "the directory was damaged");
}

#[test]
fn save_into_a_missing_directory_names_the_path() {
    let path = temp_path("missing-directory").join("scene.zl");
    let error = rich_scene()
        .save(&path)
        .expect_err("the directory does not exist");
    assert_eq!(error.kind(), ErrorKind::NotFound);
    assert!(
        error.to_string().contains(&path.display().to_string()),
        "the path is missing: {error}"
    );
}

#[test]
fn load_missing_file_names_the_path() {
    let path = temp_path("absent.zl");
    let message = error_of(Scene::load(&path), ErrorKind::NotFound);
    assert!(
        message.contains(&path.display().to_string()),
        "the path is missing: {message}"
    );
}

#[test]
fn load_invalid_file_names_the_path() {
    let path = temp_path("invalid.zl");
    fs::write(&path, "hello").unwrap();
    let result = Scene::load(&path);
    let _ = fs::remove_file(&path);
    let message = error_of(result, ErrorKind::InvalidData);
    assert!(
        message.contains(&path.display().to_string()),
        "the path is missing: {message}"
    );
}

#[test]
fn a_point_on_an_object_survives_the_file() {
    let mut scene = Scene::new();
    let circle = scene.add(Object {
        name: "c1".to_string(),
        origin: Origin::Mouse,
        construction: Construction::Circle {
            center: Expr::Constant(Value::Vector(DVec3::ZERO)),
            radius: Expr::Constant(Value::Real(2.0)),
        },
        style: ObjectStyle::default(),
    });
    let p = scene.add(Object {
        name: "P".to_string(),
        origin: Origin::Mouse,
        construction: Construction::PointOn {
            object: circle,
            parameter: Expr::Constant(Value::Real(0.75)),
        },
        style: ObjectStyle::default(),
    });
    scene.add_step(Step {
        animations: vec![Animation {
            object: p,
            property: Property::Parameter,
            to: Value::Real(TAU),
            duration: 2.0,
            delay: 0.0,
            easing: Easing::Linear,
        }],
        pause: 0.0,
    });
    let text = scene.to_zl().unwrap();
    assert_eq!(Scene::from_zl(&text).unwrap(), scene);
}

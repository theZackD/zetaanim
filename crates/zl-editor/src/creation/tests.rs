use super::*;

fn at(x: f64, y: f64) -> Click {
    Click {
        target: None,
        camera: Camera::default(),
        pixel: DVec2::new(x, y),
        point_size: 1.0,
    }
}

fn on(target: Endpoint) -> Click {
    Click {
        target: Some(target),
        ..at(0.0, 0.0)
    }
}

fn existing(id: u64) -> Endpoint {
    Endpoint::Existing(ObjectId(id))
}

fn points_a_and_b() -> Document {
    let mut document = Document::new(Scene::new(), None);
    create(Tool::Point, &mut document, at(960.0, 540.0)).unwrap();
    create(Tool::Point, &mut document, at(1095.0, 540.0)).unwrap();
    document
}

fn name(document: &Document, id: u64) -> Option<String> {
    let object = document.history.scene().get(ObjectId(id))?;
    Some(object.name.clone())
}

fn free_at(x: f64, y: f64) -> Construction {
    Construction::Point {
        position: Expr::Constant(Value::Vector(DVec3::new(x, y, 0.0))),
    }
}

#[test]
fn a_click_places_a_free_point_named_after_the_alphabet() {
    let mut document = Document::new(Scene::new(), None);
    create(Tool::Point, &mut document, at(960.0, 540.0)).unwrap();
    create(Tool::Point, &mut document, at(1095.4, 404.6)).unwrap();
    let scene = document.history.scene();
    let a = scene.get(ObjectId(0)).unwrap();
    let b = scene.get(ObjectId(1)).unwrap();
    assert_eq!(a.name, "A");
    assert_eq!(a.origin, Origin::Mouse);
    assert_eq!(a.construction, free_at(0.0, 0.0));
    assert_eq!(b.name, "B");
    assert_eq!(b.construction, free_at(1.003, 1.003));
}

#[test]
fn placing_a_point_is_undone_in_one_step() {
    let mut document = Document::new(Scene::new(), None);
    create(Tool::Point, &mut document, at(960.0, 540.0)).unwrap();
    document.undo();
    assert_eq!(name(&document, 0), None);
    assert!(!document.can_undo());
}

#[test]
fn the_point_tool_reuses_a_targeted_point_instead_of_adding_one() {
    let mut document = Document::new(Scene::new(), None);
    create(Tool::Point, &mut document, at(960.0, 540.0)).unwrap();
    create(Tool::Point, &mut document, on(existing(0))).unwrap();
    assert_eq!(name(&document, 1), None);
}

#[test]
fn a_segment_between_two_new_positions_creates_its_ends_at_the_second_click() {
    let mut document = Document::new(Scene::new(), None);
    create(Tool::Segment, &mut document, at(960.0, 540.0)).unwrap();
    assert_eq!(document.construction(), Some(Endpoint::New(DVec3::ZERO)));
    assert_eq!(name(&document, 0), None);
    create(Tool::Segment, &mut document, at(1095.0, 540.0)).unwrap();
    assert_eq!(document.construction(), None);
    let scene = document.history.scene();
    assert_eq!(
        scene.get(ObjectId(0)).unwrap().construction,
        free_at(0.0, 0.0)
    );
    assert_eq!(
        scene.get(ObjectId(1)).unwrap().construction,
        free_at(1.0, 0.0)
    );
    let segment = scene.get(ObjectId(2)).unwrap();
    assert_eq!(segment.name, "[AB]");
    assert_eq!(
        segment.construction,
        Construction::Segment {
            start: position(ObjectId(0)),
            end: position(ObjectId(1)),
        }
    );
    document.undo();
    assert_eq!(name(&document, 0), None);
    assert!(!document.can_undo());
}

#[test]
fn a_segment_between_existing_points_only_adds_the_segment() {
    let mut document = points_a_and_b();
    create(Tool::Segment, &mut document, on(existing(0))).unwrap();
    create(Tool::Segment, &mut document, on(existing(1))).unwrap();
    assert_eq!(name(&document, 2), Some("[AB]".to_string()));
    assert_eq!(name(&document, 3), None);
}

#[test]
fn segments_between_the_same_points_are_numbered() {
    let mut document = points_a_and_b();
    for (start, end) in [(0, 1), (0, 1), (1, 0)] {
        create(Tool::Segment, &mut document, on(existing(start))).unwrap();
        create(Tool::Segment, &mut document, on(existing(end))).unwrap();
    }
    assert_eq!(name(&document, 2), Some("[AB]".to_string()));
    assert_eq!(name(&document, 3), Some("[AB]2".to_string()));
    assert_eq!(name(&document, 4), Some("[BA]".to_string()));
}

#[test]
fn a_circle_has_its_center_at_the_first_click_and_goes_through_the_second() {
    let mut document = Document::new(Scene::new(), None);
    create(Tool::Circle, &mut document, at(960.0, 540.0)).unwrap();
    create(Tool::Circle, &mut document, at(1095.0, 540.0)).unwrap();
    let scene = document.history.scene();
    let circle = scene.get(ObjectId(2)).unwrap();
    assert_eq!(circle.name, "c1");
    assert_eq!(
        circle.construction,
        Construction::Circle {
            center: position(ObjectId(0)),
            radius: distance(ObjectId(0), ObjectId(1)),
        }
    );
    assert_eq!(
        scene.evaluate(0.0).values.get(&ObjectId(2)),
        Some(&ObjectValue::Circle {
            center: DVec3::ZERO,
            radius: 1.0
        })
    );
}

#[test]
fn a_second_click_on_the_first_end_is_ignored() {
    let mut document = points_a_and_b();
    let on_a = on(existing(0));
    create(Tool::Segment, &mut document, on_a).unwrap();
    create(Tool::Segment, &mut document, on_a).unwrap();
    assert_eq!(
        document.construction(),
        Some(Endpoint::Existing(ObjectId(0)))
    );
    assert_eq!(name(&document, 2), None);
    let mut document = Document::new(Scene::new(), None);
    create(Tool::Circle, &mut document, at(960.0, 540.0)).unwrap();
    create(Tool::Circle, &mut document, at(960.0, 540.0)).unwrap();
    assert_eq!(document.construction(), Some(Endpoint::New(DVec3::ZERO)));
    assert_eq!(name(&document, 0), None);
}

#[test]
fn undo_during_a_construction_only_cancels_it() {
    let mut document = Document::new(Scene::new(), None);
    create(Tool::Point, &mut document, at(960.0, 540.0)).unwrap();
    create(Tool::Segment, &mut document, at(1095.0, 540.0)).unwrap();
    document.undo();
    assert_eq!(document.construction(), None);
    assert_eq!(name(&document, 0), Some("A".to_string()));
    document.undo();
    assert_eq!(name(&document, 0), None);
}

#[test]
fn a_change_to_the_scene_abandons_the_construction() {
    let mut document = Document::new(Scene::new(), None);
    create(Tool::Segment, &mut document, at(960.0, 540.0)).unwrap();
    create(Tool::Point, &mut document, at(1095.0, 540.0)).unwrap();
    assert_eq!(document.construction(), None);
}

#[test]
fn a_new_start_waiting_for_its_second_click_can_be_targeted() {
    let scene = Scene::new();
    let evaluated = scene.evaluate(0.0);
    let start = Endpoint::New(DVec3::ZERO);
    let mark = Mark {
        pixel: DVec2::new(960.0, 540.0),
        new: true,
    };
    let find = |x: f64| {
        find_target(
            &scene,
            &evaluated,
            Some((start, mark)),
            DVec2::new(x, 540.0),
            10.0,
        )
    };
    assert_eq!(find(970.0), Some(start));
    assert_eq!(find(978.0), Some(start));
    assert_eq!(find(978.1), None);
}

#[test]
fn the_new_start_is_targeted_before_the_points_of_the_scene() {
    let mut document = Document::new(Scene::new(), None);
    create(Tool::Point, &mut document, at(963.0, 540.0)).unwrap();
    let scene = document.history.scene();
    let evaluated = scene.evaluate(0.0);
    let start = Endpoint::New(DVec3::ZERO);
    let mark = Mark {
        pixel: DVec2::new(960.0, 540.0),
        new: true,
    };
    let pixel = DVec2::new(962.0, 540.0);
    assert_eq!(
        find_target(scene, &evaluated, Some((start, mark)), pixel, 10.0),
        Some(start)
    );
    assert_eq!(
        find_target(scene, &evaluated, None, pixel, 10.0),
        Some(existing(0))
    );
}

#[test]
fn a_second_click_on_a_new_start_is_ignored() {
    let mut document = Document::new(Scene::new(), None);
    create(Tool::Segment, &mut document, at(960.0, 540.0)).unwrap();
    create(Tool::Segment, &mut document, on(Endpoint::New(DVec3::ZERO))).unwrap();
    assert_eq!(document.construction(), Some(Endpoint::New(DVec3::ZERO)));
    assert_eq!(name(&document, 0), None);
}

#[test]
fn a_click_on_a_line_places_a_point_on_it() {
    let mut document = Document::new(Scene::new(), None);
    create(Tool::Segment, &mut document, at(960.0, 540.0)).unwrap();
    create(Tool::Segment, &mut document, at(1095.0, 540.0)).unwrap();
    let click = LineClick {
        object: ObjectId(2),
        parameter: 0.25,
    };
    place_on_line(&mut document, click).unwrap();
    let scene = document.history.scene();
    let point = scene.get(ObjectId(3)).unwrap();
    assert_eq!(point.name, "C");
    assert_eq!(
        point.construction,
        Construction::PointOn {
            object: ObjectId(2),
            parameter: Expr::Constant(Value::Real(0.25)),
        }
    );
    assert_eq!(
        scene.evaluate(0.0).values.get(&ObjectId(3)),
        Some(&ObjectValue::Point(DVec3::new(0.25, 0.0, 0.0)))
    );
    document.undo();
    assert_eq!(name(&document, 3), None);
    assert_eq!(name(&document, 2), Some("[AB]".to_string()));
}

#[test]
fn the_parameter_is_rounded_to_less_than_half_a_screen_point() {
    let mut scene = Scene::new();
    let at = |x: f64| Expr::Constant(Value::Vector(DVec3::new(x, 0.0, 0.0)));
    let s = scene.add(Object {
        name: "[AB]".to_string(),
        origin: Origin::Mouse,
        construction: Construction::Segment {
            start: at(0.0),
            end: at(2.0),
        },
        style: ObjectStyle::default(),
    });
    let evaluated = scene.evaluate(0.0);
    let point_size = 2.5;
    let parameter = round_parameter(&scene, &evaluated, s, 0.123456, point_size);
    assert_eq!(parameter, 0.123);
    let camera = scene.camera(&evaluated);
    let pixel = |t: f64| {
        let position = scene.point_on(&evaluated, s, t).unwrap();
        camera.to_canvas(position, &scene.canvas()).unwrap()
    };
    let moved = pixel(parameter).distance(pixel(0.123456));
    assert!(moved < 0.5 * point_size, "{moved}");
}

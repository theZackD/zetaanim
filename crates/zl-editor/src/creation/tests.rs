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
fn positions_are_rounded_to_the_largest_power_of_ten_below_a_screen_point() {
    assert_eq!(round_to(1.23456, 0.0074), 1.235);
    assert_eq!(round_to(1.7000001, 0.05), 1.7);
    assert_eq!(round_to(-3.26159, 0.5), -3.3);
    assert_eq!(round_to(1234.0, 25.0), 1230.0);
    assert_eq!(round_to(1234.0, 250.0), 1200.0);
}

#[test]
fn rounded_positions_have_no_stray_digits() {
    for decimals in 0..=4 {
        let resolution = 10f64.powi(-decimals) * 1.5;
        for step in 0..2000 {
            let value = f64::from(step) * 0.0123457 - 12.0;
            let rounded = round_to(value, resolution);
            let written = format!("{rounded:.0$}", decimals as usize);
            assert_eq!(rounded, written.parse::<f64>().unwrap(), "{value}");
        }
    }
}

#[test]
fn rounding_near_zero_never_gives_minus_zero() {
    let rounded = round_to(-0.0004, 0.01);
    assert_eq!(rounded, 0.0);
    assert!(rounded.is_sign_positive());
}

#[test]
fn an_unusable_resolution_keeps_the_exact_value() {
    for resolution in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(round_to(1.23456, resolution), 1.23456, "{resolution}");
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

use super::*;
use std::path::Path;
use zl_scene::{Command, DVec2, DVec3, Step};

fn wait(seconds: f64) -> Step {
    Step {
        animations: Vec::new(),
        pause: seconds,
    }
}

fn modified_document() -> Document {
    let mut document = Document::new(Scene::new(), None);
    let command = Command::InsertStep {
        index: 0,
        step: wait(1.0),
    };
    document.execute(command).unwrap();
    document
}

#[test]
fn the_file_name_comes_from_the_path() {
    let document = Document::new(Scene::new(), Some(PathBuf::from("/tmp/cours/cercle.zl")));
    assert_eq!(document.file_name(), Some("cercle.zl".to_string()));
    assert_eq!(Document::new(Scene::new(), None).file_name(), None);
}

#[test]
fn saving_records_the_path_and_clears_the_modification() {
    let mut document = modified_document();
    assert!(document.history.is_modified());
    let name = format!("zetaanim-save-test-{}.zl", std::process::id());
    let path = std::env::temp_dir().join(&name);
    document.save_to(path.clone()).unwrap();
    assert!(!document.history.is_modified());
    assert_eq!(document.file_name(), Some(name));
    assert_eq!(Scene::load(&path).unwrap(), *document.history.scene());
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn a_failed_save_keeps_the_document_as_it_was() {
    let mut document = modified_document();
    let path = Path::new("/zetaanim-missing-folder/scene.zl").to_path_buf();
    assert!(document.save_to(path).is_err());
    assert!(document.history.is_modified());
    assert_eq!(document.path, None);
}

#[test]
fn undoing_keeps_the_playhead_inside_the_shorter_scene() {
    let mut scene = Scene::new();
    scene.add_step(wait(1.0));
    let mut document = Document::new(scene, None);
    let longer = Command::InsertStep {
        index: 1,
        step: wait(5.0),
    };
    document.history.execute(longer).unwrap();
    document.playback.seek(6.0, 6.0);
    document.undo();
    assert_eq!(document.playback.time(), 1.0);
    document.redo();
    assert_eq!(document.playback.time(), 1.0);
}

#[test]
fn a_construction_in_progress_can_be_undone_and_cancelled_once() {
    let mut document = Document::new(Scene::new(), None);
    assert!(!document.can_undo());
    document.start_construction(Endpoint::New(DVec3::ZERO));
    assert_eq!(document.construction(), Some(Endpoint::New(DVec3::ZERO)));
    assert!(document.can_undo());
    assert!(document.cancel_construction());
    assert!(!document.cancel_construction());
    assert!(!document.can_undo());
}

#[test]
fn a_construction_is_forgotten_when_the_history_moves() {
    let mut document = modified_document();
    document.start_construction(Endpoint::New(DVec3::ZERO));
    document.history.undo();
    assert_eq!(document.construction(), None);
}

fn free_point(x: f64) -> zl_scene::Object {
    zl_scene::Object {
        name: "P".to_string(),
        origin: zl_scene::Origin::Mouse,
        construction: zl_scene::Construction::Point {
            position: zl_scene::Expr::Constant(zl_scene::Value::Vector(DVec3::new(x, 0.0, 0.0))),
        },
        style: zl_scene::ObjectStyle::default(),
    }
}

fn segment_between(a: ObjectId, b: ObjectId) -> zl_scene::Object {
    let position = |object| zl_scene::Expr::Reference {
        object,
        property: zl_scene::Property::Position,
    };
    zl_scene::Object {
        name: "[AB]".to_string(),
        origin: zl_scene::Origin::Mouse,
        construction: zl_scene::Construction::Segment {
            start: position(a),
            end: position(b),
        },
        style: zl_scene::ObjectStyle::default(),
    }
}

#[test]
fn clearing_the_selection_says_whether_there_was_one() {
    let mut scene = Scene::new();
    let a = scene.add(free_point(0.0));
    let mut document = Document::new(scene, None);
    assert!(!document.clear_selection());
    document.select_only(a);
    assert!(document.clear_selection());
    assert!(document.selection().is_empty());
}

#[test]
fn deleting_the_selection_deletes_its_dependents_in_one_step() {
    let mut scene = Scene::new();
    let a = scene.add(free_point(0.0));
    let b = scene.add(free_point(1.0));
    let ab = scene.add(segment_between(a, b));
    let mut document = Document::new(scene, None);
    document.select_only(a);
    document.delete_selection().unwrap();
    let scene = document.history.scene();
    assert_eq!(scene.get(a), None);
    assert_eq!(scene.get(ab), None);
    assert!(scene.get(b).is_some());
    assert!(document.selection().is_empty());
    document.undo();
    assert!(document.history.scene().get(a).is_some());
    assert!(document.history.scene().get(ab).is_some());
    assert!(document.selection().is_empty());
}

#[test]
fn deleting_an_empty_selection_changes_nothing() {
    let mut document = Document::new(Scene::new(), None);
    document.delete_selection().unwrap();
    assert!(!document.history.can_undo());
}

#[test]
fn selecting_all_takes_what_the_view_can_select() {
    let mut scene = Scene::new();
    let a = scene.add(free_point(0.0));
    let b = scene.add(free_point(1.0));
    let ab = scene.add(segment_between(a, b));
    let mut hidden = free_point(2.0);
    hidden.style.point_radius = 0.0;
    scene.add(hidden);
    let mut document = Document::new(scene, None);
    document.select_all();
    assert_eq!(
        document.selection().iter().copied().collect::<Vec<_>>(),
        vec![a, b, ab]
    );
}

#[test]
fn objects_that_disappear_leave_the_selection() {
    let mut document = Document::new(Scene::new(), None);
    let id = document.history.reserve_id().unwrap();
    let insert = Command::InsertObject {
        id,
        object: Box::new(free_point(0.0)),
        index: 0,
    };
    document.execute(insert).unwrap();
    document.select_only(id);
    document.undo();
    assert!(document.selection().is_empty());
}

#[test]
fn the_selection_takes_its_dependents_away() {
    let mut scene = Scene::new();
    let a = scene.add(free_point(0.0));
    let b = scene.add(free_point(1.0));
    let ab = scene.add(segment_between(a, b));
    let mut document = Document::new(scene, None);
    document.select_only(a);
    assert_eq!(
        document.removed_with_selection().unwrap(),
        std::collections::BTreeSet::from([a, ab])
    );
}

#[test]
fn a_rectangle_selection_replaces_or_adds() {
    let mut scene = Scene::new();
    let a = scene.add(free_point(0.0));
    let b = scene.add(free_point(1.0));
    let c = scene.add(free_point(2.0));
    let mut document = Document::new(scene, None);
    document.select_only(a);
    document.select_many(vec![b], false);
    assert_eq!(document.selection(), &std::collections::BTreeSet::from([b]));
    document.select_many(vec![c], true);
    assert_eq!(
        document.selection(),
        &std::collections::BTreeSet::from([b, c])
    );
}

#[test]
fn a_rectangle_in_progress_is_kept_until_taken() {
    let mut document = Document::new(Scene::new(), None);
    assert_eq!(document.marquee(), None);
    let start = DVec2::new(10.0, 20.0);
    document.start_marquee(start);
    assert_eq!(document.marquee(), Some(start));
    assert_eq!(document.take_marquee(), Some(start));
    assert_eq!(document.marquee(), None);
}

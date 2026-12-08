use super::*;
use std::path::Path;
use zl_scene::{Command, DVec3, Step};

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

use super::*;
use zl_scene::{Command, Step};

fn wait(seconds: f64) -> Step {
    Step {
        animations: Vec::new(),
        pause: seconds,
    }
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

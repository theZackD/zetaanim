#[allow(dead_code)]
#[path = "../examples/demo_merge.rs"]
mod demo_merge;
use std::io;

use zl_scene::Scene;

#[test]
fn demo_scene_survives_a_round_trip() -> io::Result<()> {
    let scene = demo_merge::demo_scene();
    let text = scene.to_zl()?;
    let imported_scene = Scene::from_zl(&text)?;
    assert_eq!(imported_scene, scene);
    Ok(())
}

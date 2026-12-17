use super::*;

fn placement() -> Placement {
    Placement {
        frame: Rect::from_min_size(egui::pos2(100.0, 50.0), egui::vec2(960.0, 540.0)),
        fit: 0.5,
    }
}

#[test]
fn a_screen_position_on_the_canvas_gives_its_canvas_pixel() {
    let placement = placement();
    assert_eq!(placement.pixel(egui::pos2(100.0, 50.0)), Some(DVec2::ZERO));
    assert_eq!(
        placement.pixel(egui::pos2(580.0, 320.0)),
        Some(DVec2::new(960.0, 540.0))
    );
}

#[test]
fn a_screen_position_beside_the_canvas_gives_no_pixel() {
    let placement = placement();
    assert_eq!(placement.pixel(egui::pos2(99.0, 320.0)), None);
    assert_eq!(placement.pixel(egui::pos2(580.0, 591.0)), None);
}

#[test]
fn a_canvas_pixel_goes_back_to_its_screen_position() {
    let placement = placement();
    let position = egui::pos2(345.5, 123.25);
    let pixel = placement.pixel(position).unwrap();
    assert_eq!(placement.screen(pixel), position);
}

#[test]
fn a_screen_point_covers_one_over_fit_canvas_pixels() {
    assert_eq!(placement().point_size(), 2.0);
}

#[test]
fn the_evaluation_is_kept_for_its_instant_and_revision() {
    let history = History::new(zl_scene::Scene::new());
    let mut viewport = Viewport::new();
    assert!(viewport.evaluation(0.0, 0).is_none());
    let first: *const EvaluatedScene = refresh(&mut viewport.evaluated, &history, 0.0);
    let again: *const EvaluatedScene = refresh(&mut viewport.evaluated, &history, 0.0);
    assert!(std::ptr::eq(first, again));
    assert!(viewport.evaluation(0.0, 0).is_some());
    assert!(viewport.evaluation(1.0, 0).is_none());
    assert!(viewport.evaluation(0.0, 1).is_none());
    refresh(&mut viewport.evaluated, &history, 1.0);
    assert!(viewport.evaluation(1.0, 0).is_some());
    assert!(viewport.evaluation(0.0, 0).is_none());
}

#[test]
fn a_panel_drawn_before_the_preview_fills_the_same_cache() {
    let history = History::new(zl_scene::Scene::new());
    let mut viewport = Viewport::new();
    let first: *const EvaluatedScene = viewport.evaluated(&history, 2.0);
    assert!(
        viewport
            .evaluation(2.0, 0)
            .is_some_and(|scene| std::ptr::eq(scene, first))
    );
}

#[test]
fn a_screen_position_beside_the_canvas_still_has_a_canvas_pixel() {
    let placement = placement();
    assert_eq!(placement.pixel(egui::pos2(80.0, 50.0)), None);
    assert_eq!(
        placement.canvas_pixel(egui::pos2(80.0, 50.0)),
        DVec2::new(-40.0, 0.0)
    );
}

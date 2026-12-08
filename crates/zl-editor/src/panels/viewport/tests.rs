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

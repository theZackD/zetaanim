use eframe::egui;
use egui::{Color32, Pos2, Vec2};

pub struct Viewport {
    canvas_size: Vec2,
    background: Color32,
    point: Pos2,
    color: Color32,
    radius: f32,
}

impl Viewport {
    pub fn new() -> Self {
        Viewport {
            canvas_size: egui::vec2(1920.0, 1080.0),
            background: Color32::WHITE,
            point: egui::pos2(960.0, 540.0),
            color: Color32::from_rgb(40, 90, 200),
            radius: 8.0,
        }
    }
}

pub fn show(ui: &mut egui::Ui, viewport: &mut Viewport) {
    let (panel, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
    let scale = (panel.rect.width() / viewport.canvas_size.x)
        .min(panel.rect.height() / viewport.canvas_size.y);
    if scale <= 0.0 {
        return;
    }
    let canvas = egui::Rect::from_center_size(panel.rect.center(), viewport.canvas_size * scale);
    painter.rect_filled(canvas, 0.0, viewport.background);
    let center = canvas.min + viewport.point.to_vec2() * scale;
    let grab_side = (viewport.radius * scale * 4.0).max(20.0);
    let handle = ui.interact(
        egui::Rect::from_center_size(center, Vec2::splat(grab_side)),
        ui.make_persistent_id("point"),
        egui::Sense::drag(),
    );
    if handle.dragged() {
        viewport.point += handle.drag_delta() / scale;
        viewport.point = viewport
            .point
            .clamp(Pos2::ZERO, viewport.canvas_size.to_pos2());
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    } else if handle.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
    painter.circle_filled(
        canvas.min + viewport.point.to_vec2() * scale,
        viewport.radius * scale,
        viewport.color,
    );
}

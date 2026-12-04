use eframe::egui;
use egui::{Color32, Rect, TextureHandle, TextureOptions};
use zl_scene::History;

pub struct Viewport {
    texture: Option<TextureHandle>,
    rendered: Option<Rendered>,
}

#[derive(Clone, Copy, PartialEq)]
struct Rendered {
    time: f64,
    width: u32,
    height: u32,
    revision: u64,
}

impl Viewport {
    pub fn new() -> Self {
        Viewport {
            texture: None,
            rendered: None,
        }
    }
}

pub fn show(ui: &mut egui::Ui, viewport: &mut Viewport, history: &History, time: f64) {
    let scene = history.scene();
    let canvas = scene.canvas();
    let canvas_width = canvas.format.width() as f32;
    let canvas_height = canvas.format.height() as f32;
    let (panel, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
    let fit = (panel.rect.width() / canvas_width).min(panel.rect.height() / canvas_height);
    if fit <= 0.0 {
        return;
    }
    let frame = Rect::from_center_size(
        panel.rect.center(),
        egui::vec2(canvas_width, canvas_height) * fit,
    );

    let pixels_per_unit = fit * ui.ctx().pixels_per_point();
    let width = (canvas_width * pixels_per_unit).round() as u32;
    let height = (canvas_height * pixels_per_unit).round() as u32;
    if width == 0 || height == 0 {
        return;
    }
    let wanted = Rendered {
        time,
        width,
        height,
        revision: history.revision(),
    };
    if viewport.rendered != Some(wanted) {
        let evaluated = scene.evaluate(time);
        let primitives = scene.primitives(&evaluated);
        let image = zl_render::render(
            &primitives,
            canvas.background,
            width,
            height,
            f64::from(pixels_per_unit),
        );
        if let Some(image) = image {
            let size = [width as usize, height as usize];
            let pixels = egui::ColorImage::from_rgba_unmultiplied(size, &image.to_rgba());
            match &mut viewport.texture {
                Some(texture) => texture.set(pixels, TextureOptions::LINEAR),
                None => {
                    let texture = ui
                        .ctx()
                        .load_texture("scene", pixels, TextureOptions::LINEAR);
                    viewport.texture = Some(texture);
                }
            }
            viewport.rendered = Some(wanted);
        }
    }

    if let Some(texture) = &viewport.texture {
        let whole = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        painter.image(texture.id(), frame, whole, Color32::WHITE);
    }
}

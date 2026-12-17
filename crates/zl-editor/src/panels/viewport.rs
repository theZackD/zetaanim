use eframe::egui;
use egui::{Color32, Rect, TextureHandle, TextureOptions};
use zl_scene::{DVec2, EvaluatedScene, History};

pub struct Viewport {
    texture: Option<TextureHandle>,
    rendered: Option<Rendered>,
    evaluated: Option<Evaluated>,
}

struct Evaluated {
    time: f64,
    revision: u64,
    scene: EvaluatedScene,
}

#[derive(Clone, Copy, PartialEq)]
struct Rendered {
    time: f64,
    width: u32,
    height: u32,
    revision: u64,
}

pub struct View {
    pub response: egui::Response,
    pub placement: Placement,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    frame: Rect,
    fit: f32,
}

impl Placement {
    pub fn pixel(&self, position: egui::Pos2) -> Option<DVec2> {
        self.frame
            .contains(position)
            .then(|| self.canvas_pixel(position))
    }

    pub fn canvas_pixel(&self, position: egui::Pos2) -> DVec2 {
        let offset = position - self.frame.min;
        let fit = f64::from(self.fit);
        DVec2::new(f64::from(offset.x) / fit, f64::from(offset.y) / fit)
    }

    pub fn screen(&self, pixel: DVec2) -> egui::Pos2 {
        self.frame.min + egui::vec2(pixel.x as f32, pixel.y as f32) * self.fit
    }

    pub fn point_size(&self) -> f64 {
        1.0 / f64::from(self.fit)
    }
}

impl Viewport {
    pub fn new() -> Self {
        Viewport {
            texture: None,
            rendered: None,
            evaluated: None,
        }
    }

    pub fn evaluation(&self, time: f64, revision: u64) -> Option<&EvaluatedScene> {
        let evaluated = self.evaluated.as_ref()?;
        (evaluated.time == time && evaluated.revision == revision).then_some(&evaluated.scene)
    }

    pub fn evaluated(&mut self, history: &History, time: f64) -> &EvaluatedScene {
        refresh(&mut self.evaluated, history, time)
    }
}

fn refresh<'a>(
    evaluated: &'a mut Option<Evaluated>,
    history: &History,
    time: f64,
) -> &'a EvaluatedScene {
    let revision = history.revision();
    if evaluated
        .as_ref()
        .is_some_and(|cached| cached.time != time || cached.revision != revision)
    {
        *evaluated = None;
    }
    &evaluated
        .get_or_insert_with(|| Evaluated {
            time,
            revision,
            scene: history.scene().evaluate(time),
        })
        .scene
}

pub fn show(
    ui: &mut egui::Ui,
    viewport: &mut Viewport,
    history: &History,
    time: f64,
    margin: f32,
) -> Option<View> {
    let scene = history.scene();
    let canvas = scene.canvas();
    let canvas_width = canvas.format.width() as f32;
    let canvas_height = canvas.format.height() as f32;
    let (panel, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
    let area = panel.rect.shrink(margin);
    let fit = (area.width() / canvas_width).min(area.height() / canvas_height);
    if fit <= 0.0 {
        return None;
    }
    let frame =
        Rect::from_center_size(area.center(), egui::vec2(canvas_width, canvas_height) * fit);

    let pixels_per_unit = fit * ui.ctx().pixels_per_point();
    let width = (canvas_width * pixels_per_unit).round() as u32;
    let height = (canvas_height * pixels_per_unit).round() as u32;
    if width == 0 || height == 0 {
        return None;
    }
    let wanted = Rendered {
        time,
        width,
        height,
        revision: history.revision(),
    };
    let evaluated = refresh(&mut viewport.evaluated, history, time);
    if viewport.rendered != Some(wanted) {
        let primitives = scene.primitives(evaluated);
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
    Some(View {
        response: panel,
        placement: Placement { frame, fit },
    })
}

#[cfg(test)]
mod tests;

use crate::document::Document;
use crate::language::Language;
use crate::theme::strong_family;
use eframe::egui;
use zl_scene::{CanvasFormat, Color, Command};

pub fn show(ui: &mut egui::Ui, document: &mut Document, language: Language) {
    ui.label(egui::RichText::new(language.canvas()).family(strong_family()));
    ui.add_space(8.0);
    let original = document.history.scene().canvas();
    let mut canvas = original;
    egui::Grid::new("canvas_settings")
        .num_columns(2)
        .spacing([12.0, 8.0])
        .show(ui, |ui| {
            ui.label(language.format());
            egui::ComboBox::from_id_salt("canvas_format")
                .selected_text(format_text(canvas.format, language))
                .show_ui(ui, |ui| {
                    for format in CanvasFormat::ALL {
                        let text = format_text(format, language);
                        ui.selectable_value(&mut canvas.format, format, text);
                    }
                });
            ui.end_row();
            ui.label(language.background());
            color_button(ui, &mut canvas.background);
            ui.end_row();
            ui.label(language.foreground());
            color_button(ui, &mut canvas.foreground);
            ui.end_row();
        });
    if canvas == original {
        return;
    }
    let command = Command::SetCanvas(canvas);
    let result = if canvas.format == original.format {
        document.execute_merging(command)
    } else {
        document.execute(command)
    };
    result.expect("a canvas change is never refused");
}

fn format_text(format: CanvasFormat, language: Language) -> String {
    format!(
        "{} · {} × {}",
        language.canvas_format(format),
        format.width(),
        format.height()
    )
}

fn color_button(ui: &mut egui::Ui, color: &mut Color) {
    let mut edited = egui::Color32::from_rgba_unmultiplied(color.r, color.g, color.b, color.a);
    let alpha = egui::color_picker::Alpha::Opaque;
    if egui::color_picker::color_edit_button_srgba(ui, &mut edited, alpha).changed() {
        let [r, g, b, a] = edited.to_srgba_unmultiplied();
        *color = Color { r, g, b, a };
    }
}

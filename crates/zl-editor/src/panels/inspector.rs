use crate::alert;
use crate::document::Document;
use crate::fields::{bound_variable, fields};
use crate::formula::formula_job;
use crate::language::Language;
use crate::names::{name_job, plain_name};
use crate::restyle::{self, Change, Shared, Summary, Swatch};
use crate::selection;
use crate::theme::{InspectorStyle, strong_family};
use crate::tools;
use eframe::egui;
use std::collections::BTreeSet;
use std::ops::RangeInclusive;
use zl_scene::{CanvasFormat, Color, Command, LineStyle, Object, ObjectId, Scene};

const LINE_STYLES: [LineStyle; 3] = [LineStyle::Solid, LineStyle::Dashed, LineStyle::Dotted];

pub fn show(
    ui: &mut egui::Ui,
    document: &mut Document,
    language: Language,
    style: &InspectorStyle,
) {
    if document.selection().is_empty() {
        canvas(ui, document, language);
    } else {
        selected(ui, document, language, style);
    }
}

fn canvas(ui: &mut egui::Ui, document: &mut Document, language: Language) {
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

fn selected(
    ui: &mut egui::Ui,
    document: &mut Document,
    language: Language,
    style: &InspectorStyle,
) {
    let ids = document.selection().clone();
    title(ui, document, &ids, language);
    if ids.len() == 1
        && let Some(object) = ids.first().and_then(|id| document.history.scene().get(*id))
    {
        properties(ui, document.history.scene(), object, language);
    }
    let summary = restyle::summary(document.history.scene(), &ids);
    let foreground = document.history.scene().canvas().foreground;
    let heading = if ids.len() > 1 {
        language.common_style()
    } else {
        language.style()
    };
    if let Some(change) = common_style(ui, heading, summary, foreground, language, style)
        && let Some(command) = restyle::command(document.history.scene(), &ids, change)
        && let Err(error) = document.execute_merging(command)
    {
        alert::command_failure(language.cannot_restyle(), &error, language);
    }
    if restyle::draws(document.history.scene(), &ids) {
        order(ui, document, language);
    }
}

fn title(ui: &mut egui::Ui, document: &Document, ids: &BTreeSet<ObjectId>, language: Language) {
    let scene = document.history.scene();
    let single = if ids.len() == 1 {
        ids.first().and_then(|id| scene.get(*id))
    } else {
        None
    };
    match single {
        Some(object) => {
            let size = egui::TextStyle::Body.resolve(ui.style()).size;
            let font = egui::FontId::new(size, strong_family());
            let format = egui::TextFormat::simple(font, egui::Color32::PLACEHOLDER);
            let mut title = name_job(&object.name, &format);
            let kind = format!(" ({})", language.kind(&object.construction));
            title.append(&kind, 0.0, format);
            ui.label(title)
        }
        None => {
            let text = egui::RichText::new(language.objects_selected(ids.len()));
            ui.label(text.family(strong_family()))
        }
    };
    if ids.len() > 1 {
        ui.weak(language.applies_to_all());
    }
    ui.add_space(12.0);
}

fn properties(ui: &mut egui::Ui, scene: &Scene, object: &Object, language: Language) {
    ui.label(egui::RichText::new(language.properties()).family(strong_family()));
    ui.add_space(8.0);
    let variable = bound_variable(&object.construction).map(plain_name);
    let font = egui::TextStyle::Monospace.resolve(ui.style());
    let format = egui::TextFormat::simple(font, egui::Color32::PLACEHOLDER);
    for (field, expr) in fields(&object.construction) {
        ui.weak(language.field(field, variable.as_deref().unwrap_or_default()));
        ui.label(formula_job(&scene.formula(expr), &format));
        ui.add_space(6.0);
    }
    ui.add_space(6.0);
}

fn common_style(
    ui: &mut egui::Ui,
    heading: &str,
    summary: Summary,
    foreground: Color,
    language: Language,
    style: &InspectorStyle,
) -> Option<Change> {
    if summary.color == Shared::Absent {
        return None;
    }
    let mut change = None;
    ui.label(egui::RichText::new(heading).family(strong_family()));
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(language.color());
        ui.weak(color_text(summary.color, language));
    });
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::Vec2::splat(style.swatch_gap);
        for swatch in Swatch::ALL {
            let color = swatch.color();
            let on = summary.color == Shared::Same(Some(color));
            if swatch_button(ui, color, on, style)
                .on_hover_text(language.swatch(swatch))
                .clicked()
            {
                change = Some(Change::Color(Some(color)));
            }
        }
    });
    ui.horizontal(|ui| {
        let automatic = ui
            .selectable_label(summary.color == Shared::Same(None), language.automatic())
            .on_hover_text(language.automatic_help());
        if automatic.clicked() {
            change = Some(Change::Color(None));
        }
        ui.label(language.other_color());
        let current = match summary.color {
            Shared::Same(Some(color)) => color,
            Shared::Absent | Shared::Same(None) | Shared::Mixed { .. } => foreground,
        };
        let mut edited = current;
        color_button(ui, &mut edited);
        if edited != current {
            change = Some(Change::Color(Some(edited)));
        }
    });
    ui.add_space(4.0);
    egui::Grid::new("common_style")
        .num_columns(2)
        .spacing([12.0, 8.0])
        .show(ui, |ui| {
            let width = size_row(
                ui,
                language.line_width(),
                summary.width,
                1.0..=12.0,
                language,
            );
            if let Some(width) = width {
                change = Some(Change::Width(width));
            }
            let radius = size_row(
                ui,
                language.point_size(),
                summary.point_radius,
                3.0..=16.0,
                language,
            );
            if let Some(radius) = radius {
                change = Some(Change::PointRadius(radius));
            }
            if summary.line != Shared::Absent {
                ui.label(language.stroke());
                ui.horizontal(|ui| {
                    for line in LINE_STYLES {
                        let on = summary.line == Shared::Same(line);
                        if ui.selectable_label(on, language.line_style(line)).clicked() {
                            change = Some(Change::Line(line));
                        }
                    }
                });
                ui.end_row();
            }
        });
    ui.add_space(12.0);
    change
}

fn color_text(color: Shared<Option<Color>>, language: Language) -> String {
    match color {
        Shared::Same(Some(color)) => format!("#{:02X}{:02X}{:02X}", color.r, color.g, color.b),
        Shared::Same(None) => language.automatic().to_string(),
        Shared::Absent | Shared::Mixed { .. } => language.mixed().to_string(),
    }
}

fn swatch_button(
    ui: &mut egui::Ui,
    color: Color,
    on: bool,
    style: &InspectorStyle,
) -> egui::Response {
    let size = egui::Vec2::splat(style.swatch);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let fill = egui::Color32::from_rgba_unmultiplied(color.r, color.g, color.b, color.a);
    let painter = ui.painter();
    painter.rect(
        rect,
        style.corner_radius,
        fill,
        style.swatch_border,
        egui::StrokeKind::Inside,
    );
    if on {
        painter.rect_stroke(
            rect.expand(style.selected_gap),
            style.corner_radius,
            style.selected,
            egui::StrokeKind::Outside,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn size_row(
    ui: &mut egui::Ui,
    label: &str,
    shared: Shared<f64>,
    range: RangeInclusive<f64>,
    language: Language,
) -> Option<f64> {
    let (mut value, text) = match shared {
        Shared::Absent => return None,
        Shared::Same(value) => (value, format!("{} px", language.number(value))),
        Shared::Mixed { first } => (first, language.mixed().to_string()),
    };
    ui.label(label);
    let edited = ui
        .horizontal(|ui| {
            let slider = egui::Slider::new(&mut value, range)
                .step_by(1.0)
                .clamping(egui::SliderClamping::Edits)
                .show_value(false);
            let changed = ui.add(slider).changed();
            ui.weak(text);
            changed
        })
        .inner;
    ui.end_row();
    edited.then_some(value)
}

fn order(ui: &mut egui::Ui, document: &mut Document, language: Language) {
    ui.label(egui::RichText::new(language.order()).family(strong_family()));
    ui.add_space(8.0);
    let ids: Vec<ObjectId> = document.selection().iter().copied().collect();
    let scene = document.history.scene();
    let mut chosen = None;
    ui.horizontal_wrapped(|ui| {
        for action in selection::ORDER_ACTIONS {
            let enabled = scene.reorder(&ids, action).is_some();
            let shortcut = ui.ctx().format_shortcut(&tools::reorder_shortcut(action));
            let button = egui::Button::new(language.reorder(action));
            if ui
                .add_enabled(enabled, button)
                .on_hover_text(shortcut)
                .clicked()
            {
                chosen = Some(action);
            }
        }
    });
    if let Some(action) = chosen {
        selection::reorder(document, action, language);
    }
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

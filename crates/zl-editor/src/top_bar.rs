use crate::file_menu::{self, FileAction};
use crate::language::Language;
use eframe::egui;
use std::f32::consts::{FRAC_PI_2, PI};

pub const UNDO: egui::KeyboardShortcut =
    egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::Z);
pub const REDO: egui::KeyboardShortcut = egui::KeyboardShortcut::new(
    egui::Modifiers::COMMAND.plus(egui::Modifiers::SHIFT),
    egui::Key::Z,
);

pub struct Logo<'a> {
    pub texture: Option<&'a egui::TextureHandle>,
    pub height: f32,
}

pub struct FileStatus<'a> {
    pub name: &'a str,
    pub modified: bool,
    pub dot: egui::Color32,
}

pub struct HistoryState {
    pub can_undo: bool,
    pub can_redo: bool,
}

pub enum Action {
    File(FileAction),
    Undo,
    Redo,
}

#[derive(Clone, Copy)]
enum Arrow {
    Back,
    Forward,
}

pub fn show(
    ui: &mut egui::Ui,
    height: f32,
    logo: Logo,
    file: FileStatus,
    history: HistoryState,
    language: &mut Language,
) -> Option<Action> {
    let mut action = None;
    egui::Panel::top("top_bar")
        .exact_size(height)
        .show(ui, |ui| {
            let background = ui.interact(
                ui.max_rect(),
                ui.make_persistent_id("top_bar_background"),
                egui::Sense::click(),
            );
            if background.double_clicked() {
                let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                if cfg!(target_os = "macos") {
                    ui.add_space(76.0);
                }
                match logo.texture {
                    Some(texture) => {
                        let size = texture.size_vec2();
                        let width = size.x * logo.height / size.y;
                        ui.image((texture.id(), egui::vec2(width, logo.height)));
                    }
                    None => {
                        ui.label(
                            egui::RichText::new("ZetaAnim").family(crate::theme::strong_family()),
                        );
                    }
                }
                if let Some(chosen) = file_menu::menu(ui, *language) {
                    action = Some(Action::File(chosen));
                }
                ui.separator();
                file_status(ui, &file, *language);
                ui.separator();
                let undo = format!("{} ({})", language.undo(), ui.ctx().format_shortcut(&UNDO));
                if history_button(ui, Arrow::Back, history.can_undo, &undo) {
                    action = Some(Action::Undo);
                }
                let redo = format!("{} ({})", language.redo(), ui.ctx().format_shortcut(&REDO));
                if history_button(ui, Arrow::Forward, history.can_redo, &redo) {
                    action = Some(Action::Redo);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(10.0);
                    language_selector(ui, language);
                });
            });
        });
    action
}

fn file_status(ui: &mut egui::Ui, file: &FileStatus, language: Language) {
    let status = if file.modified {
        language.unsaved_changes()
    } else {
        language.saved()
    };
    let (rect, dot) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 4.0, file.dot);
    dot.on_hover_text(status);
    ui.weak(file.name).on_hover_text(status);
}

fn history_button(ui: &mut egui::Ui, arrow: Arrow, enabled: bool, tooltip: &str) -> bool {
    let button = egui::Button::new("")
        .frame_when_inactive(false)
        .min_size(egui::vec2(32.0, 32.0));
    let response = ui
        .add_enabled(enabled, button)
        .on_hover_text(tooltip)
        .on_disabled_hover_text(tooltip);
    let color = if enabled {
        ui.visuals().text_color()
    } else {
        ui.visuals().weak_text_color()
    };
    draw_arrow(ui.painter(), response.rect, arrow, color);
    response.clicked()
}

fn draw_arrow(painter: &egui::Painter, rect: egui::Rect, arrow: Arrow, color: egui::Color32) {
    let scale = 0.9;
    let origin = rect.center() - egui::vec2(10.0, 10.0) * scale;
    let at = |x: f32, y: f32| {
        let x = match arrow {
            Arrow::Back => x,
            Arrow::Forward => 20.0 - x,
        };
        origin + egui::vec2(x, y) * scale
    };
    let stroke = egui::Stroke::new(1.7 * scale, color);
    let head = vec![at(7.0, 5.0), at(3.5, 8.5), at(7.0, 12.0)];
    painter.add(egui::Shape::line(head, stroke));
    let mut tail = vec![at(4.0, 8.5), at(12.0, 8.5)];
    for index in 1..=12 {
        let angle = -FRAC_PI_2 + PI * index as f32 / 12.0;
        tail.push(at(12.0 + 4.5 * angle.cos(), 13.0 + 4.5 * angle.sin()));
    }
    tail.push(at(9.0, 17.5));
    painter.add(egui::Shape::line(tail, stroke));
}

fn language_selector(ui: &mut egui::Ui, language: &mut Language) {
    egui::ComboBox::from_id_salt("language")
        .selected_text(language.name())
        .show_ui(ui, |ui| {
            for candidate in Language::ALL {
                ui.selectable_value(language, candidate, candidate.name());
            }
        });
    globe(ui);
}

fn globe(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
    let stroke = egui::Stroke::new(1.3, ui.visuals().text_color());
    let center = rect.center();
    let radius = 6.5;
    let painter = ui.painter();
    painter.circle_stroke(center, radius, stroke);
    painter.add(egui::Shape::ellipse_stroke(
        center,
        egui::vec2(radius * 0.45, radius),
        stroke,
    ));
    painter.hline((center.x - radius)..=(center.x + radius), center.y, stroke);
}

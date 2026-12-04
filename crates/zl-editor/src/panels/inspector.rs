use crate::language::Language;
use crate::panels::Panel;
use eframe::egui;

pub fn show(ui: &mut egui::Ui, language: Language) {
    ui.label(language.panel(Panel::Inspector));
}

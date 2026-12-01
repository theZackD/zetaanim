use eframe::egui;

pub fn show(ui: &mut egui::Ui, height: f32) {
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
                ui.label("ZetaAnim");
            });
        });
}

use eframe::egui;

pub struct Logo<'a> {
    pub texture: Option<&'a egui::TextureHandle>,
    pub height: f32,
}

pub fn show(ui: &mut egui::Ui, height: f32, logo: Logo, file_name: &str) {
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
                ui.separator();
                ui.weak(file_name);
            });
        });
}

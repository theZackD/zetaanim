use crate::panels::Panel;
use eframe::egui;
use egui_dock::{DockArea, DockState, NodeIndex};
use std::path::PathBuf;
use zl_scene::Scene;
#[cfg(target_os = "macos")]
mod mac_titlebar;
mod panels;
mod playback;
mod theme;
mod top_bar;

struct EditorApp {
    dock: DockState<Panel>,
    theme: theme::Theme,
    top_bar_height: f32,
    logo: Option<egui::TextureHandle>,
    file_name: String,
    panels: Panels,
}

struct Panels {
    scene: Scene,
    accent: egui::Stroke,
    timeline_style: theme::TimelineStyle,
    viewport: panels::viewport::Viewport,
    playback: playback::Playback,
}

impl eframe::App for EditorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let duration = self.panels.scene.duration();
        if !ctx.text_edit_focused()
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Space))
        {
            self.panels.playback.toggle(duration);
        }
        if self.panels.playback.playing() {
            let dt = ctx.input(|i| i.stable_dt);
            self.panels.playback.advance(f64::from(dt), duration);
            ctx.request_repaint();
        }
        let logo = top_bar::Logo {
            texture: self.logo.as_ref(),
            height: self.theme.logo_height(),
        };
        top_bar::show(ui, self.top_bar_height, logo, &self.file_name);
        let style = self.theme.dock_style(ui.style());
        self.panels.accent = self.theme.tab_accent();
        self.panels.timeline_style = self.theme.timeline_style();
        DockArea::new(&mut self.dock)
            .style(style)
            .show_leaf_collapse_buttons(false)
            .show_close_buttons(false)
            .show_leaf_close_all_buttons(false)
            .show_inside(ui, &mut self.panels);
    }
}

impl EditorApp {
    fn new(cc: &eframe::CreationContext, scene: Scene, file_name: String) -> Self {
        let theme = theme::Theme::classic();
        theme.apply(&cc.egui_ctx);
        #[cfg(target_os = "macos")]
        let top_bar_height = mac_titlebar::install(cc).unwrap_or(theme.top_bar_height());
        #[cfg(not(target_os = "macos"))]
        let top_bar_height = theme.top_bar_height();
        let logo = load_logo(&cc.egui_ctx, theme.logo());
        let mut dock = DockState::new(vec![Panel::Viewport]);
        let tree = dock.main_surface_mut();
        let [top, _] = tree.split_below(NodeIndex::root(), 0.69, vec![Panel::Timeline]);
        let [center, _] = tree.split_left(top, 0.18, vec![Panel::Scene]);
        tree.split_right(center, 0.73, vec![Panel::Inspector]);
        let panels = Panels {
            scene,
            accent: theme.tab_accent(),
            timeline_style: theme.timeline_style(),
            viewport: panels::viewport::Viewport::new(),
            playback: playback::Playback::new(),
        };
        EditorApp {
            dock,
            theme,
            top_bar_height,
            logo,
            file_name,
            panels,
        }
    }
}

impl egui_dock::TabViewer for Panels {
    type Tab = Panel;

    fn id(&mut self, tab: &mut Panel) -> egui::Id {
        egui::Id::unique(*tab)
    }

    fn title(&mut self, tab: &mut Panel) -> egui::WidgetText {
        egui::RichText::new(tab.title())
            .family(theme::strong_family())
            .into()
    }

    fn on_tab_button(&mut self, _tab: &mut Panel, response: &egui::Response) {
        let rect = response.rect;
        response.ctx.layer_painter(response.layer_id).hline(
            rect.x_range(),
            rect.top() + self.accent.width / 2.0,
            self.accent,
        );
    }

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Panel) {
        match tab {
            Panel::Scene => panels::scene::show(ui),
            Panel::Viewport => {
                panels::viewport::show(ui, &mut self.viewport, &self.scene, self.playback.time())
            }
            Panel::Inspector => panels::inspector::show(ui),
            Panel::Timeline => {
                let before = self.playback.time();
                panels::timeline::show(ui, &mut self.playback, &self.scene, &self.timeline_style);
                if self.playback.time() != before {
                    ui.ctx().request_repaint();
                }
            }
        }
    }

    fn scroll_bars(&self, tab: &Panel) -> [bool; 2] {
        match tab {
            Panel::Viewport | Panel::Timeline => [false, false],
            Panel::Scene | Panel::Inspector => [true, true],
        }
    }
}

pub fn run(file: Option<PathBuf>) -> Result<(), Box<dyn std::error::Error>> {
    let scene = match &file {
        Some(path) => Scene::load(path)?,
        None => Scene::new(),
    };
    let file_name = file_name(&file);
    let mut viewport = egui::ViewportBuilder::default()
        .with_fullsize_content_view(true)
        .with_titlebar_shown(false)
        .with_title_shown(false)
        .with_maximized(true)
        .with_min_inner_size([1024.0, 640.0]);
    match eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")) {
        Ok(icon) => viewport = viewport.with_icon(icon),
        Err(error) => eprintln!("application icon: {error}"),
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "ZetaAnim",
        options,
        Box::new(move |cc| Ok(Box::new(EditorApp::new(cc, scene, file_name)))),
    )?;
    Ok(())
}

fn file_name(file: &Option<PathBuf>) -> String {
    if let Some(path) = file
        && let Some(name) = path.file_name()
    {
        return name.to_string_lossy().into_owned();
    }
    "Sans titre".to_string()
}

fn load_logo(ctx: &egui::Context, png: &[u8]) -> Option<egui::TextureHandle> {
    match eframe::icon_data::from_png_bytes(png) {
        Ok(image) => {
            let size = [image.width as usize, image.height as usize];
            let pixels = egui::ColorImage::from_rgba_unmultiplied(size, &image.rgba);
            Some(ctx.load_texture("logo", pixels, egui::TextureOptions::LINEAR))
        }
        Err(error) => {
            eprintln!("logo: {error}");
            None
        }
    }
}

use crate::panels::Panel;
use eframe::egui;
use egui_dock::{DockArea, DockState, NodeIndex};
#[cfg(target_os = "macos")]
mod mac_titlebar;
mod panels;
mod theme;
mod top_bar;

struct EditorApp {
    dock: DockState<Panel>,
    theme: theme::Theme,
    top_bar_height: f32,
    panels: Panels,
}

struct Panels {
    accent: egui::Stroke,
    timeline_style: theme::TimelineStyle,
    viewport: panels::viewport::Viewport,
    timeline: panels::timeline::Timeline,
}

impl eframe::App for EditorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        top_bar::show(ui, self.top_bar_height);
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
    fn new(cc: &eframe::CreationContext) -> Self {
        let theme = theme::Theme::classic();
        theme.apply(&cc.egui_ctx);
        #[cfg(target_os = "macos")]
        let top_bar_height = mac_titlebar::install(cc).unwrap_or(theme.top_bar_height());
        #[cfg(not(target_os = "macos"))]
        let top_bar_height = theme.top_bar_height();
        let mut dock = DockState::new(vec![Panel::Viewport]);
        let tree = dock.main_surface_mut();
        let [top, _] = tree.split_below(NodeIndex::root(), 0.74, vec![Panel::Timeline]);
        let [center, _] = tree.split_left(top, 0.18, vec![Panel::Scene]);
        tree.split_right(center, 0.73, vec![Panel::Inspector]);
        let panels = Panels {
            accent: theme.tab_accent(),
            timeline_style: theme.timeline_style(),
            viewport: panels::viewport::Viewport::new(),
            timeline: panels::timeline::Timeline::new(),
        };
        EditorApp {
            dock,
            theme,
            top_bar_height,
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
        tab.title().into()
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
            Panel::Viewport => panels::viewport::show(ui, &mut self.viewport),
            Panel::Inspector => panels::inspector::show(ui),
            Panel::Timeline => panels::timeline::show(ui, &mut self.timeline, &self.timeline_style),
        }
    }

    fn scroll_bars(&self, tab: &Panel) -> [bool; 2] {
        match tab {
            Panel::Viewport | Panel::Timeline => [false, false],
            Panel::Scene | Panel::Inspector => [true, true],
        }
    }
}

pub fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false)
            .with_maximized(true)
            .with_min_inner_size([1024.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        "ZetaAnim",
        options,
        Box::new(|cc| Ok(Box::new(EditorApp::new(cc)))),
    )
}

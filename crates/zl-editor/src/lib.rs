use crate::document::Document;
use crate::language::Language;
use crate::panels::Panel;
use eframe::egui;
use egui_dock::{DockArea, DockState, NodeIndex};
use std::io;
use std::path::PathBuf;
use zl_scene::Scene;
mod alert;
mod creation;
mod document;
mod drag;
mod fields;
mod file_menu;
mod formula;
mod language;
#[cfg(target_os = "macos")]
mod macos;
mod names;
mod overlay;
mod panels;
mod playback;
mod restyle;
mod rounding;
mod selection;
mod theme;
mod tools;
mod top_bar;

const LANGUAGE_KEY: &str = "language";

struct EditorApp {
    dock: DockState<Panel>,
    theme: theme::Theme,
    top_bar_height: f32,
    logo: Option<egui::TextureHandle>,
    startup_error: Option<(PathBuf, io::Error)>,
    panels: Panels,
}

struct Panels {
    document: Document,
    language: Language,
    tool: tools::Tool,
    accent: egui::Stroke,
    timeline_style: theme::TimelineStyle,
    toolbar_style: theme::ToolbarStyle,
    viewport_style: theme::ViewportStyle,
    inspector_style: theme::InspectorStyle,
    scene_style: theme::SceneStyle,
    scene_tree: panels::scene::Tree,
}

impl eframe::App for EditorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if let Some((path, error)) = self.startup_error.take() {
            file_menu::report_open_failure(&path, &error, self.panels.language);
        }
        if ctx.input(|i| i.viewport().close_requested())
            && !file_menu::may_discard(&mut self.panels.document, self.panels.language)
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        if let Some(action) = file_menu::shortcut(&ctx) {
            self.panels.file(action);
        }
        match tools::shortcut(&ctx) {
            Some(tools::Request::Choose(tool)) => self.panels.choose(tool),
            Some(tools::Request::Escape) => self.panels.escape(),
            Some(tools::Request::SelectAll) => self.panels.document.select_all(),
            Some(tools::Request::Delete) => {
                selection::delete(&mut self.panels.document, self.panels.language)
            }
            Some(tools::Request::Reorder(action)) => {
                selection::reorder(&mut self.panels.document, action, self.panels.language)
            }
            None => {}
        }
        let document = &mut self.panels.document;
        if !ctx.text_edit_focused() {
            if ctx.input_mut(|i| i.consume_shortcut(&top_bar::REDO)) {
                document.redo();
            } else if ctx.input_mut(|i| i.consume_shortcut(&top_bar::UNDO)) {
                document.undo();
            }
        }
        let duration = document.history.scene().duration();
        if !ctx.text_edit_focused()
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Space))
        {
            document.playback.toggle(duration);
        }
        if document.playback.playing() {
            let dt = ctx.input(|i| i.stable_dt);
            document.playback.advance(f64::from(dt), duration);
            ctx.request_repaint();
        }
        let logo = top_bar::Logo {
            texture: self.logo.as_ref(),
            height: self.theme.logo_height(),
        };
        let document = &mut self.panels.document;
        let file_name = document.file_name();
        let modified = document.history.is_modified();
        let file = top_bar::FileStatus {
            name: match &file_name {
                Some(name) => name.as_str(),
                None => self.panels.language.untitled(),
            },
            modified,
            dot: self.theme.file_dot(modified),
        };
        let history = top_bar::HistoryState {
            can_undo: document.can_undo(),
            can_redo: document.history.can_redo(),
        };
        let before = self.panels.language;
        let action = top_bar::show(
            ui,
            self.top_bar_height,
            logo,
            file,
            history,
            &mut self.panels.language,
        );
        match action {
            Some(top_bar::Action::File(chosen)) => self.panels.file(chosen),
            Some(top_bar::Action::Undo) => document.undo(),
            Some(top_bar::Action::Redo) => document.redo(),
            None => {}
        }
        if self.panels.language != before {
            ctx.request_repaint();
        }
        let style = self.theme.dock_style(ui.style());
        self.panels.accent = self.theme.tab_accent();
        self.panels.timeline_style = self.theme.timeline_style();
        self.panels.toolbar_style = self.theme.toolbar_style();
        self.panels.viewport_style = self.theme.viewport_style();
        self.panels.inspector_style = self.theme.inspector_style();
        self.panels.scene_style = self.theme.scene_style();
        let selection = self.panels.document.selection().clone();
        let revision = self.panels.document.history.revision();
        let hovered = self.panels.scene_tree.hovered();
        DockArea::new(&mut self.dock)
            .style(style)
            .show_leaf_collapse_buttons(false)
            .show_close_buttons(false)
            .show_leaf_close_all_buttons(false)
            .show_inside(ui, &mut self.panels);
        let document = &self.panels.document;
        if *document.selection() != selection
            || document.history.revision() != revision
            || self.panels.scene_tree.hovered() != hovered
        {
            ctx.request_repaint();
        }
        if !ctx.input(|i| i.pointer.any_down()) {
            self.panels.document.history.close_merge();
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string(LANGUAGE_KEY, self.panels.language.code().to_string());
    }
}

impl EditorApp {
    fn new(
        cc: &eframe::CreationContext,
        scene: Scene,
        path: Option<PathBuf>,
        startup_error: Option<(PathBuf, io::Error)>,
    ) -> Self {
        let theme = theme::Theme::classic();
        theme.apply(&cc.egui_ctx);
        #[cfg(target_os = "macos")]
        let top_bar_height = macos::install(cc).unwrap_or(theme.top_bar_height());
        #[cfg(not(target_os = "macos"))]
        let top_bar_height = theme.top_bar_height();
        let logo = load_logo(&cc.egui_ctx, theme.logo());
        let saved = cc
            .storage
            .and_then(|storage| storage.get_string(LANGUAGE_KEY));
        let system = sys_locale::get_locale();
        let language = Language::initial(saved.as_deref(), system.as_deref());
        let mut dock = DockState::new(vec![Panel::Viewport]);
        let tree = dock.main_surface_mut();
        let [top, _] = tree.split_below(NodeIndex::root(), 0.69, vec![Panel::Timeline]);
        let [center, _] = tree.split_left(top, 0.18, vec![Panel::Scene]);
        tree.split_right(center, 0.73, vec![Panel::Inspector]);
        let panels = Panels {
            document: Document::new(scene, path),
            language,
            tool: tools::Tool::Select,
            accent: theme.tab_accent(),
            timeline_style: theme.timeline_style(),
            toolbar_style: theme.toolbar_style(),
            viewport_style: theme.viewport_style(),
            inspector_style: theme.inspector_style(),
            scene_style: theme.scene_style(),
            scene_tree: panels::scene::Tree::default(),
        };
        EditorApp {
            dock,
            theme,
            top_bar_height,
            logo,
            startup_error,
            panels,
        }
    }
}

impl Panels {
    fn choose(&mut self, tool: tools::Tool) {
        if tool != self.tool {
            self.document.cancel_construction();
            self.tool = tool;
        }
    }

    fn file(&mut self, action: file_menu::FileAction) {
        if matches!(
            action,
            file_menu::FileAction::New | file_menu::FileAction::Open
        ) {
            self.scene_tree.cancel_renaming();
        }
        file_menu::run(action, &mut self.document, self.language);
    }

    fn escape(&mut self) {
        if !self.scene_tree.cancel_renaming()
            && !self.document.cancel_construction()
            && !drag::cancel(&mut self.document)
            && !self.scene_tree.cancel_drag()
            && self.document.take_marquee().is_none()
            && !self.document.clear_selection()
        {
            self.choose(tools::Tool::Select);
        }
    }
}

impl egui_dock::TabViewer for Panels {
    type Tab = Panel;

    fn id(&mut self, tab: &mut Panel) -> egui::Id {
        egui::Id::unique(*tab)
    }

    fn title(&mut self, tab: &mut Panel) -> egui::WidgetText {
        egui::RichText::new(self.language.panel(*tab))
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
            Panel::Scene => panels::scene::show(
                ui,
                &mut self.document,
                &mut self.scene_tree,
                self.language,
                &self.scene_style,
            ),
            Panel::Viewport => {
                if let Some(tool) =
                    tools::toolbar(ui, self.tool, self.language, &self.toolbar_style)
                {
                    self.choose(tool);
                }
                let document = &mut self.document;
                let view = panels::viewport::show(
                    ui,
                    &mut document.viewport,
                    &document.history,
                    document.playback.time(),
                    self.viewport_style.margin,
                );
                if let Some(view) = view {
                    selection::show(ui, document, &view, &self.viewport_style);
                    if let Some(id) = self.scene_tree.hovered() {
                        selection::show_hovered(ui, document, &view, &self.viewport_style, id);
                    }
                    match self.tool {
                        tools::Tool::Select => {
                            let rename = selection::interact(
                                ui,
                                document,
                                &view,
                                &self.viewport_style,
                                self.language,
                            );
                            if let Some(id) = rename {
                                self.scene_tree.rename(document.history.scene(), id);
                                ui.ctx().request_repaint();
                            }
                        }
                        tools::Tool::Point
                        | tools::Tool::Segment
                        | tools::Tool::Circle
                        | tools::Tool::PointOn => creation::interact(
                            ui,
                            self.tool,
                            document,
                            &view,
                            &self.viewport_style,
                            self.language,
                        ),
                    }
                }
            }
            Panel::Inspector => panels::inspector::show(
                ui,
                &mut self.document,
                self.language,
                &self.inspector_style,
            ),
            Panel::Timeline => {
                let document = &mut self.document;
                let before = document.playback.time();
                panels::timeline::show(
                    ui,
                    &mut document.playback,
                    document.history.scene(),
                    &self.timeline_style,
                    self.language,
                );
                if document.playback.time() != before {
                    ui.ctx().request_repaint();
                }
            }
        }
    }

    fn tab_style_override(
        &self,
        tab: &Panel,
        global_style: &egui_dock::TabStyle,
    ) -> Option<egui_dock::TabStyle> {
        match tab {
            Panel::Viewport => {
                let mut style = global_style.clone();
                style.tab_body.inner_margin = egui::Margin::ZERO;
                style.tab_body.bg_fill = self.viewport_style.background;
                Some(style)
            }
            Panel::Scene => {
                let mut style = global_style.clone();
                style.tab_body.inner_margin = egui::Margin::ZERO;
                Some(style)
            }
            Panel::Inspector | Panel::Timeline => None,
        }
    }

    fn scroll_bars(&self, tab: &Panel) -> [bool; 2] {
        match tab {
            Panel::Viewport | Panel::Timeline | Panel::Scene => [false, false],
            Panel::Inspector => [true, true],
        }
    }
}

pub fn run(file: Option<PathBuf>) -> Result<(), Box<dyn std::error::Error>> {
    let (scene, path, startup_error) = match file {
        Some(path) => match Scene::load(&path) {
            Ok(scene) => (scene, Some(path), None),
            Err(error) => (Scene::new(), None, Some((path, error))),
        },
        None => (Scene::new(), None, None),
    };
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
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        "ZetaAnim",
        options,
        Box::new(move |cc| Ok(Box::new(EditorApp::new(cc, scene, path, startup_error)))),
    )?;
    Ok(())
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

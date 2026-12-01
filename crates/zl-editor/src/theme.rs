use eframe::egui;
use egui::Color32;

pub struct Theme {
    panel: Color32,
    field: Color32,
    text: Color32,
    gutter: Color32,
    gap: f32,
    head: Color32,
    head_height: f32,
    top_bar_height: f32,
    accent: Color32,
    muted: Color32,
    stroke: Color32,
    playhead: Color32,
    raised: Color32,
    card_border: Color32,
    steps: [Color32; 3],
}

#[derive(Clone, Copy)]
pub struct TimelineStyle {
    pub text: Color32,
    pub muted: Color32,
    pub baseline: Color32,
    pub playhead: Color32,
    pub card: Color32,
    pub card_border: Color32,
    pub card_active: Color32,
    pub chip_border: Color32,
    pub bar: Color32,
    pub steps: [Color32; 3],
}

impl Theme {
    pub fn classic() -> Self {
        Theme {
            panel: Color32::from_rgb(35, 35, 35),
            field: Color32::from_rgb(25, 25, 25),
            text: Color32::from_rgb(216, 216, 216),
            gutter: Color32::from_rgb(13, 13, 13),
            gap: 2.0,
            head: Color32::from_rgb(27, 27, 27),
            head_height: 30.0,
            top_bar_height: 40.0,
            accent: Color32::from_rgb(31, 114, 208),
            muted: Color32::from_rgb(156, 156, 156),
            stroke: Color32::from_rgb(68, 68, 68),
            playhead: Color32::from_rgb(90, 162, 238),
            raised: Color32::from_rgb(45, 45, 45),
            card_border: Color32::from_rgb(60, 60, 60),
            steps: [
                Color32::from_rgb(201, 161, 59),
                Color32::from_rgb(62, 156, 147),
                Color32::from_rgb(140, 107, 194),
            ],
        }
    }

    pub fn timeline_style(&self) -> TimelineStyle {
        TimelineStyle {
            text: self.text,
            muted: self.muted,
            baseline: self.stroke,
            playhead: self.playhead,
            card: self.raised,
            card_border: self.card_border,
            card_active: self.playhead,
            chip_border: self.stroke,
            bar: self.field,
            steps: self.steps,
        }
    }

    pub fn top_bar_height(&self) -> f32 {
        self.top_bar_height
    }

    pub fn tab_accent(&self) -> egui::Stroke {
        egui::Stroke::new(2.0, self.accent)
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let visuals = egui::Visuals {
            panel_fill: self.panel,
            window_fill: self.panel,
            extreme_bg_color: self.field,
            override_text_color: Some(self.text),
            ..egui::Visuals::dark()
        };
        ctx.set_theme(egui::Theme::Dark);
        ctx.set_visuals_of(egui::Theme::Dark, visuals);
    }

    pub fn dock_style(&self, egui_style: &egui::Style) -> egui_dock::Style {
        let mut style = egui_dock::Style::from_egui(egui_style);
        style.separator.width = self.gap;
        style.separator.color_idle = self.gutter;
        style.tab_bar.bg_fill = self.head;
        style.tab_bar.height = self.head_height;
        style.tab.active.outline_color = self.panel;
        style.tab.focused.outline_color = self.panel;
        style
    }
}

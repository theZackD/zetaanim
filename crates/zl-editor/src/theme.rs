use std::sync::Arc;

use eframe::egui;
use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, TextStyle};

const TEXT_FONT: &str = "text";
const STRONG_FONT: &str = "strong";
const MONO_FONT: &str = "mono";

pub fn strong_family() -> FontFamily {
    FontFamily::Name(STRONG_FONT.into())
}

pub struct Theme {
    base: egui::Theme,
    corner_radius: u8,
    border_width: f32,
    active_border_width: f32,
    panel: Color32,
    field: Color32,
    text: Color32,
    gutter: Color32,
    gap: f32,
    head: Color32,
    head_height: f32,
    top_bar_height: f32,
    toolbar_height: f32,
    tool_size: f32,
    view_margin: f32,
    highlight_width: f32,
    highlight_gap: f32,
    marquee_width: f32,
    swatch_size: f32,
    swatch_gap: f32,
    swatch_offset: f32,
    swatch_border: Color32,
    row_height: f32,
    row_padding: f32,
    row_gap: f32,
    glyph_size: f32,
    glyph_width: f32,
    small_button: f32,
    small_icon_size: f32,
    small_text_size: f32,
    section_space: f32,
    section_gap: f32,
    dependent_dot: f32,
    insertion_width: f32,
    logo: &'static [u8],
    logo_height: f32,
    text_font: &'static [u8],
    strong_font: &'static [u8],
    mono_font: &'static [u8],
    text_size: f32,
    accent: Color32,
    on_accent: Color32,
    muted: Color32,
    stroke: Color32,
    playhead: Color32,
    raised: Color32,
    card_border: Color32,
    steps: [Color32; 3],
    line: Color32,
    hover: Color32,
    raised_hover: Color32,
    saved: Color32,
    preview: Color32,
    selection: Color32,
    selected_row: Color32,
    selected_kind: Color32,
    accent_text: Color32,
    error: Color32,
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
    pub transport: Color32,
    pub line: Color32,
    pub button: Color32,
    pub button_hover: Color32,
    pub icon_hover: Color32,
    pub corner_radius: u8,
    pub border_width: f32,
    pub active_border_width: f32,
}

#[derive(Clone, Copy)]
pub struct ToolbarStyle {
    pub height: f32,
    pub padding: f32,
    pub background: Color32,
    pub line: Color32,
    pub button: f32,
    pub icon: Color32,
    pub selected: Color32,
    pub selected_icon: Color32,
    pub hover: Color32,
    pub help: Color32,
    pub corner_radius: u8,
}

#[derive(Clone, Copy)]
pub struct InspectorStyle {
    pub swatch: f32,
    pub swatch_gap: f32,
    pub swatch_border: egui::Stroke,
    pub selected: egui::Stroke,
    pub selected_gap: f32,
    pub corner_radius: u8,
}

#[derive(Clone, Copy)]
pub struct SceneStyle {
    pub head_height: f32,
    pub head_padding: f32,
    pub button: f32,
    pub icon_size: f32,
    pub icon: Color32,
    pub hover: Color32,
    pub line: Color32,
    pub row_height: f32,
    pub padding: f32,
    pub gap: f32,
    pub glyph: f32,
    pub glyph_width: f32,
    pub small_text: f32,
    pub section_space: f32,
    pub section_gap: f32,
    pub panel: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub selected: Color32,
    pub selected_text: Color32,
    pub selected_kind: Color32,
    pub dependent: Color32,
    pub dot: f32,
    pub insertion: egui::Stroke,
    pub invalid: egui::Stroke,
    pub corner_radius: u8,
}

#[derive(Clone, Copy)]
pub struct ViewportStyle {
    pub background: Color32,
    pub margin: f32,
    pub highlight: egui::Stroke,
    pub highlight_gap: f32,
    pub selected: Color32,
    pub marquee: egui::Stroke,
}

impl Theme {
    pub fn classic() -> Self {
        Theme {
            base: egui::Theme::Dark,
            corner_radius: 2,
            border_width: 1.0,
            active_border_width: 2.0,
            panel: Color32::from_rgb(35, 35, 35),
            field: Color32::from_rgb(25, 25, 25),
            text: Color32::from_rgb(216, 216, 216),
            gutter: Color32::from_rgb(13, 13, 13),
            gap: 2.0,
            head: Color32::from_rgb(27, 27, 27),
            head_height: 30.0,
            top_bar_height: 40.0,
            toolbar_height: 40.0,
            tool_size: 30.0,
            view_margin: 6.0,
            highlight_width: 2.0,
            highlight_gap: 3.0,
            marquee_width: 1.0,
            swatch_size: 24.0,
            swatch_gap: 7.0,
            swatch_offset: 2.0,
            swatch_border: Color32::from_rgba_unmultiplied(255, 255, 255, 51),
            row_height: 24.0,
            row_padding: 14.0,
            row_gap: 9.0,
            glyph_size: 14.0,
            glyph_width: 1.5,
            small_button: 26.0,
            small_icon_size: 16.0,
            small_text_size: 11.0,
            section_space: 10.0,
            section_gap: 3.0,
            dependent_dot: 7.0,
            insertion_width: 2.0,
            logo: include_bytes!("../assets/classic.png"),
            logo_height: 20.0,
            text_font: include_bytes!("../assets/fonts/SourceSans3-Regular.ttf"),
            strong_font: include_bytes!("../assets/fonts/SourceSans3-SemiBold.ttf"),
            mono_font: include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"),
            text_size: 13.0,
            accent: Color32::from_rgb(31, 114, 208),
            on_accent: Color32::WHITE,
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
            line: Color32::from_rgb(54, 54, 54),
            hover: Color32::from_rgb(48, 48, 48),
            saved: Color32::from_rgb(76, 175, 122),
            raised_hover: Color32::from_rgb(58, 58, 58),
            preview: Color32::from_rgb(24, 24, 24),
            selection: Color32::from_rgba_unmultiplied(31, 114, 208, 90),
            selected_row: Color32::from_rgb(36, 73, 111),
            selected_kind: Color32::from_rgb(185, 205, 227),
            accent_text: Color32::from_rgb(90, 162, 238),
            error: Color32::from_rgb(232, 89, 79),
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
            transport: self.head,
            line: self.line,
            button: self.raised,
            button_hover: self.raised_hover,
            icon_hover: self.hover,
            corner_radius: self.corner_radius,
            border_width: self.border_width,
            active_border_width: self.active_border_width,
        }
    }

    pub fn toolbar_style(&self) -> ToolbarStyle {
        ToolbarStyle {
            height: self.toolbar_height,
            padding: self.view_margin,
            background: self.panel,
            line: self.line,
            button: self.tool_size,
            icon: self.text,
            selected: self.accent,
            selected_icon: self.on_accent,
            hover: self.hover,
            help: self.muted,
            corner_radius: self.corner_radius,
        }
    }

    pub fn inspector_style(&self) -> InspectorStyle {
        InspectorStyle {
            swatch: self.swatch_size,
            swatch_gap: self.swatch_gap,
            swatch_border: egui::Stroke::new(self.border_width, self.swatch_border),
            selected: egui::Stroke::new(self.active_border_width, self.accent),
            selected_gap: self.swatch_offset,
            corner_radius: self.corner_radius,
        }
    }

    pub fn scene_style(&self) -> SceneStyle {
        SceneStyle {
            head_height: self.head_height,
            head_padding: self.view_margin,
            button: self.small_button,
            icon_size: self.small_icon_size,
            icon: self.text,
            hover: self.hover,
            line: self.line,
            row_height: self.row_height,
            padding: self.row_padding,
            gap: self.row_gap,
            glyph: self.glyph_size,
            glyph_width: self.glyph_width,
            small_text: self.small_text_size,
            section_space: self.section_space,
            section_gap: self.section_gap,
            panel: self.panel,
            text: self.text,
            muted: self.muted,
            selected: self.selected_row,
            selected_text: self.on_accent,
            selected_kind: self.selected_kind,
            dependent: self.accent_text,
            dot: self.dependent_dot,
            insertion: egui::Stroke::new(self.insertion_width, self.accent),
            invalid: egui::Stroke::new(self.active_border_width, self.error),
            corner_radius: self.corner_radius,
        }
    }

    pub fn viewport_style(&self) -> ViewportStyle {
        ViewportStyle {
            background: self.preview,
            margin: self.view_margin,
            highlight: egui::Stroke::new(self.highlight_width, self.accent),
            highlight_gap: self.highlight_gap,
            selected: self.selection,
            marquee: egui::Stroke::new(self.marquee_width, self.accent),
        }
    }

    pub fn top_bar_height(&self) -> f32 {
        self.top_bar_height
    }

    pub fn logo(&self) -> &'static [u8] {
        self.logo
    }

    pub fn logo_height(&self) -> f32 {
        self.logo_height
    }

    pub fn file_dot(&self, modified: bool) -> Color32 {
        if modified { self.accent } else { self.saved }
    }

    pub fn tab_accent(&self) -> egui::Stroke {
        egui::Stroke::new(2.0, self.accent)
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let mut visuals = egui::Visuals {
            panel_fill: self.panel,
            window_fill: self.panel,
            extreme_bg_color: self.field,
            override_text_color: Some(self.text),
            ..self.base.default_visuals()
        };
        let radius = CornerRadius::same(self.corner_radius);
        for widget in [
            &mut visuals.widgets.noninteractive,
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
            &mut visuals.widgets.open,
        ] {
            widget.corner_radius = radius;
        }
        visuals.window_corner_radius = radius;
        visuals.menu_corner_radius = radius;
        ctx.set_fonts(self.font_definitions());
        ctx.set_theme(self.base);
        ctx.style_mut_of(self.base, |style| {
            style.visuals = visuals;
            for text_style in [TextStyle::Body, TextStyle::Button] {
                style
                    .text_styles
                    .insert(text_style, FontId::proportional(self.text_size));
            }
        });
    }

    fn font_definitions(&self) -> FontDefinitions {
        let mut fonts = FontDefinitions::default();
        for (name, bytes) in [
            (TEXT_FONT, self.text_font),
            (STRONG_FONT, self.strong_font),
            (MONO_FONT, self.mono_font),
        ] {
            fonts
                .font_data
                .insert(name.to_string(), Arc::new(FontData::from_static(bytes)));
        }
        let fallbacks = fonts
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default();
        let mut strong = vec![STRONG_FONT.to_string()];
        strong.extend(fallbacks);
        fonts.families.insert(strong_family(), strong);
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, TEXT_FONT.to_string());
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .insert(0, MONO_FONT.to_string());
        fonts
    }

    pub fn dock_style(&self, egui_style: &egui::Style) -> egui_dock::Style {
        let mut style = egui_dock::Style::from_egui(egui_style);
        style.separator.width = self.gap;
        style.separator.color_idle = self.gutter;
        style.tab_bar.bg_fill = self.head;
        style.tab_bar.height = self.head_height;
        style.tab_bar.corner_radius = CornerRadius {
            nw: self.corner_radius,
            ne: self.corner_radius,
            sw: 0,
            se: 0,
        };
        style.tab.active.outline_color = self.panel;
        style.tab.focused.outline_color = self.panel;
        style
    }
}

#[cfg(test)]
mod tests;

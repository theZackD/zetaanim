use crate::language::Language;
use crate::theme::ToolbarStyle;
use eframe::egui;
use zl_scene::Reorder;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Select,
    Point,
    Segment,
    Circle,
    PointOn,
}

impl Tool {
    pub const ALL: [Tool; 5] = [
        Tool::Select,
        Tool::Point,
        Tool::Segment,
        Tool::Circle,
        Tool::PointOn,
    ];

    fn shortcut(self) -> egui::KeyboardShortcut {
        let key = match self {
            Tool::Select => egui::Key::V,
            Tool::Point => egui::Key::P,
            Tool::Segment => egui::Key::S,
            Tool::Circle => egui::Key::C,
            Tool::PointOn => egui::Key::O,
        };
        egui::KeyboardShortcut::new(egui::Modifiers::NONE, key)
    }
}

pub const SELECT_ALL: egui::KeyboardShortcut =
    egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::A);

const REORDERS: [(egui::KeyboardShortcut, Reorder); 4] = [
    (
        egui::KeyboardShortcut::new(
            egui::Modifiers::ALT
                .plus(egui::Modifiers::COMMAND)
                .plus(egui::Modifiers::SHIFT),
            egui::Key::ArrowUp,
        ),
        Reorder::Front,
    ),
    (
        egui::KeyboardShortcut::new(
            egui::Modifiers::ALT
                .plus(egui::Modifiers::COMMAND)
                .plus(egui::Modifiers::SHIFT),
            egui::Key::ArrowDown,
        ),
        Reorder::Back,
    ),
    (
        egui::KeyboardShortcut::new(
            egui::Modifiers::ALT.plus(egui::Modifiers::COMMAND),
            egui::Key::ArrowUp,
        ),
        Reorder::Forward,
    ),
    (
        egui::KeyboardShortcut::new(
            egui::Modifiers::ALT.plus(egui::Modifiers::COMMAND),
            egui::Key::ArrowDown,
        ),
        Reorder::Backward,
    ),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Request {
    Choose(Tool),
    Escape,
    SelectAll,
    Delete,
    Reorder(Reorder),
}

pub fn shortcut(ctx: &egui::Context) -> Option<Request> {
    if ctx.text_edit_focused() || egui::Popup::is_any_open(ctx) {
        return None;
    }
    ctx.input_mut(|i| {
        if i.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
            return Some(Request::Escape);
        }
        if i.consume_shortcut(&SELECT_ALL) {
            return Some(Request::SelectAll);
        }
        for (shortcut, action) in REORDERS {
            if i.consume_shortcut(&shortcut) {
                return Some(Request::Reorder(action));
            }
        }
        if i.consume_key(egui::Modifiers::NONE, egui::Key::Backspace)
            || i.consume_key(egui::Modifiers::NONE, egui::Key::Delete)
        {
            return Some(Request::Delete);
        }
        Tool::ALL
            .into_iter()
            .find(|tool| i.consume_shortcut(&tool.shortcut()))
            .map(Request::Choose)
    })
}

pub fn toolbar(
    ui: &mut egui::Ui,
    tool: Tool,
    language: Language,
    style: &ToolbarStyle,
) -> Option<Tool> {
    let size = egui::vec2(ui.available_width(), style.height);
    let strip = egui::Rect::from_min_size(ui.cursor().min, size);
    let painter = ui.painter();
    painter.rect_filled(strip, egui::CornerRadius::ZERO, style.background);
    painter.hline(
        strip.x_range(),
        strip.bottom() - 0.5,
        egui::Stroke::new(1.0, style.line),
    );
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    let mut chosen = None;
    ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.set_min_size(size);
        ui.add_space(style.padding);
        for candidate in Tool::ALL {
            if button(ui, candidate, tool == candidate, language, style).clicked() {
                chosen = Some(candidate);
            }
        }
        ui.separator();
        let help = egui::RichText::new(language.tool_help(tool)).color(style.help);
        ui.add(egui::Label::new(help).truncate());
    });
    chosen
}

fn button(
    ui: &mut egui::Ui,
    tool: Tool,
    selected: bool,
    language: Language,
    style: &ToolbarStyle,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::Vec2::splat(style.button), egui::Sense::click());
    let fill = if selected {
        style.selected
    } else if response.hovered() {
        style.hover
    } else {
        egui::Color32::TRANSPARENT
    };
    let painter = ui.painter();
    painter.rect_filled(rect, style.corner_radius, fill);
    let color = if selected {
        style.selected_icon
    } else {
        style.icon
    };
    icon(painter, rect.center(), tool, color);
    let name = language.tool(tool);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, name));
    let shortcut = ui.ctx().format_shortcut(&tool.shortcut());
    response.on_hover_text(format!("{name} ({shortcut})"))
}

fn icon(painter: &egui::Painter, center: egui::Pos2, tool: Tool, color: egui::Color32) {
    let at = |x: f32, y: f32| center + egui::vec2(x, y);
    let stroke = egui::Stroke::new(1.7, color);
    match tool {
        Tool::Select => {
            let head = vec![at(-4.0, -7.0), at(5.0, 2.5), at(-4.0, 6.0)];
            let tail = vec![at(-1.4, 3.4), at(0.4, 2.6), at(3.2, 7.6), at(1.4, 8.4)];
            painter.add(egui::Shape::convex_polygon(head, color, egui::Stroke::NONE));
            painter.add(egui::Shape::convex_polygon(tail, color, egui::Stroke::NONE));
        }
        Tool::Point => {
            painter.circle_filled(center, 3.5, color);
        }
        Tool::Segment => {
            let (start, end) = (at(-6.0, 6.0), at(6.0, -6.0));
            painter.line_segment([start, end], stroke);
            painter.circle_filled(start, 2.2, color);
            painter.circle_filled(end, 2.2, color);
        }
        Tool::Circle => {
            painter.circle_stroke(center, 7.0, stroke);
        }
        Tool::PointOn => {
            painter.circle_stroke(center, 6.0, stroke);
            painter.circle_filled(at(4.2, -4.2), 2.6, color);
        }
    }
}

#[cfg(test)]
mod tests;

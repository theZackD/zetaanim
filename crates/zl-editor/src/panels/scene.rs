use crate::alert;
use crate::document::Document;
use crate::language::Language;
use crate::names::{name_job, plain_name};
use crate::selection::{self, Click};
use crate::theme::{SceneStyle, strong_family};
use crate::tools;
use eframe::egui;
use egui::text::{TextFormat, TextWrapping};
use std::collections::BTreeSet;
use zl_scene::{Construction, EvaluatedScene, Object, ObjectId, Scene, typed_name};

const MIN_CONTRAST: f32 = 1.5;
const EDGE_ROWS_PER_SECOND: f32 = 12.0;

const SELECT_ALL_ICON: [&[(f32, f32)]; 10] = [
    &[(3.0, 3.0), (6.0, 3.0)],
    &[(9.0, 3.0), (11.0, 3.0)],
    &[(14.0, 3.0), (17.0, 3.0), (17.0, 6.0)],
    &[(17.0, 9.0), (17.0, 11.0)],
    &[(17.0, 14.0), (17.0, 17.0), (14.0, 17.0)],
    &[(11.0, 17.0), (9.0, 17.0)],
    &[(6.0, 17.0), (3.0, 17.0), (3.0, 14.0)],
    &[(3.0, 11.0), (3.0, 9.0)],
    &[(3.0, 6.0), (3.0, 3.0)],
    &[(7.0, 10.0), (9.0, 12.0), (13.0, 8.0)],
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Section {
    Parameters,
    Cameras,
    Figures,
}

impl Section {
    pub const ALL: [Section; 3] = [Section::Parameters, Section::Cameras, Section::Figures];

    fn of(construction: &Construction) -> Section {
        match construction {
            Construction::Number { .. } => Section::Parameters,
            Construction::Camera { .. } => Section::Cameras,
            Construction::Point { .. }
            | Construction::PointOn { .. }
            | Construction::Segment { .. }
            | Construction::Circle { .. }
            | Construction::Graph { .. }
            | Construction::Curve { .. } => Section::Figures,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Glyph {
    Parameter,
    Camera,
    Point,
    Segment,
    Circle,
    Curve,
}

impl Glyph {
    fn of(construction: &Construction) -> Glyph {
        match construction {
            Construction::Number { .. } => Glyph::Parameter,
            Construction::Camera { .. } => Glyph::Camera,
            Construction::Point { .. } | Construction::PointOn { .. } => Glyph::Point,
            Construction::Segment { .. } => Glyph::Segment,
            Construction::Circle { .. } => Glyph::Circle,
            Construction::Graph { .. } | Construction::Curve { .. } => Glyph::Curve,
        }
    }
}

#[derive(Default)]
pub struct Tree {
    seen: BTreeSet<ObjectId>,
    hovered: Option<ObjectId>,
    dragging: bool,
    renaming: Option<Renaming>,
}

struct Renaming {
    id: ObjectId,
    text: String,
    opening: bool,
}

enum Ending {
    Accept(String),
    Cancel,
}

impl Tree {
    pub fn rename(&mut self, scene: &Scene, id: ObjectId) {
        if let Some(object) = scene.get(id) {
            self.renaming = Some(Renaming {
                id,
                text: object.name.clone(),
                opening: true,
            });
        }
    }

    pub fn cancel_renaming(&mut self) -> bool {
        self.renaming.take().is_some()
    }

    pub fn hovered(&self) -> Option<ObjectId> {
        self.hovered
    }

    pub fn cancel_drag(&mut self) -> bool {
        std::mem::take(&mut self.dragging)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Marks {
    selected: bool,
    dependent: bool,
    undefined: bool,
}

pub fn show(
    ui: &mut egui::Ui,
    document: &mut Document,
    tree: &mut Tree,
    language: Language,
    style: &SceneStyle,
) {
    if head(ui, language, style) {
        document.select_all();
    }
    let time = document.playback.time();
    let evaluated = document.viewport.evaluated(&document.history, time);
    let undefined = undefined(document.history.scene(), evaluated);
    let scene = document.history.scene();
    if tree
        .renaming
        .as_ref()
        .is_some_and(|renaming| scene.get(renaming.id).is_none())
    {
        tree.renaming = None;
    }
    let dependents = dependents(scene, document.selection());
    let sections = sections(scene);
    let revealed = revealed(&sections, document.selection(), &tree.seen);
    let figures = sections
        .iter()
        .find(|(section, _)| *section == Section::Figures)
        .map_or(&[][..], |(_, ids)| ids.as_slice());
    let movable = figures.iter().any(|id| document.selection().contains(id));
    let mut clicked = None;
    let mut hovered = None;
    let mut grabbed = None;
    let mut dropped = None;
    let mut ending = None;
    let mut double_clicked = None;
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut figure_rects = Vec::new();
            let mut dragging = false;
            let mut released = false;
            if sections.iter().all(|(_, ids)| ids.is_empty()) {
                section_label(ui, language.no_objects(), style);
            }
            for (section, ids) in &sections {
                if ids.is_empty() {
                    continue;
                }
                section_label(ui, language.section(*section), style);
                for id in ids {
                    let Some(object) = scene.get(*id) else {
                        continue;
                    };
                    let marks = Marks {
                        selected: document.selection().contains(id),
                        dependent: dependents.contains(id),
                        undefined: undefined.contains(id),
                    };
                    let editing = tree
                        .renaming
                        .as_ref()
                        .is_some_and(|renaming| renaming.id == *id);
                    let (mut response, name_area) =
                        row(ui, *id, object, marks, editing, language, style);
                    if editing && let Some(renaming) = tree.renaming.as_mut() {
                        ending = name_field(ui, name_area, renaming, scene, language, style);
                    }
                    if *section == Section::Figures {
                        figure_rects.push(response.rect);
                    }
                    if response.drag_started() {
                        grabbed = Some(*id);
                    }
                    dragging |= response.dragged();
                    released |= response.drag_stopped();
                    if revealed == Some(*id) {
                        response.scroll_to_me(None);
                    }
                    if response.hovered() {
                        hovered = Some(*id);
                        let help = help(scene, object, marks, language);
                        if !help.is_empty() {
                            response = response.on_hover_text(help);
                        }
                    }
                    if response.clicked() {
                        clicked = Some(*id);
                    }
                    if response.double_clicked() {
                        double_clicked = Some(*id);
                    }
                }
            }
            let active = (tree.dragging || grabbed.is_some()) && (dragging || released);
            if active {
                let gap = insertion(ui, &figure_rects, movable, style);
                if released {
                    dropped = gap;
                }
            }
            tree.dragging = active && !released;
        });
    tree.hovered = hovered;
    let shift = ui.input(|i| i.modifiers.shift);
    if let Some(id) = grabbed
        && !document.selection().contains(&id)
    {
        selection::apply(
            document,
            Click {
                target: Some(id),
                shift,
            },
        );
    }
    if let Some(gap) = dropped {
        move_selection(document, figures, gap, language);
    }
    if let Some(id) = clicked {
        selection::apply(
            document,
            Click {
                target: Some(id),
                shift,
            },
        );
    }
    if let Some(ending) = ending
        && let Some(renaming) = tree.renaming.take()
    {
        match ending {
            Ending::Accept(name) => rename_object(document, renaming.id, &name, language),
            Ending::Cancel => {}
        }
    }
    if let Some(id) = double_clicked {
        tree.rename(document.history.scene(), id);
        ui.ctx().request_repaint();
    }
    tree.seen = document.selection().clone();
}

fn name_field(
    ui: &mut egui::Ui,
    area: egui::Rect,
    renaming: &mut Renaming,
    scene: &Scene,
    language: Language,
    style: &SceneStyle,
) -> Option<Ending> {
    let id = ui.make_persistent_id(("rename", renaming.id));
    let field = egui::TextEdit::singleline(&mut renaming.text).id(id);
    let response = ui.put(area, field);
    if renaming.opening {
        renaming.opening = false;
        response.request_focus();
        response.scroll_to_me(None);
        select_all(ui.ctx(), id, &renaming.text);
    }
    let name = typed_name(&renaming.text);
    let problem = scene.check_name(renaming.id, &name).err();
    if let Some(problem) = problem {
        ui.painter().rect_stroke(
            response.rect,
            style.corner_radius,
            style.invalid,
            egui::StrokeKind::Outside,
        );
        if response.has_focus() {
            response.show_tooltip_text(language.name_error(problem));
        }
    }
    if !response.lost_focus() {
        return None;
    }
    if problem.is_none() {
        return Some(Ending::Accept(name));
    }
    if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
        response.request_focus();
        return None;
    }
    Some(Ending::Cancel)
}

fn select_all(ctx: &egui::Context, id: egui::Id, text: &str) {
    if let Some(mut state) = egui::text_edit::TextEditState::load(ctx, id) {
        let end = egui::text::CCursor::new(text.chars().count());
        let all = egui::text::CCursorRange::two(egui::text::CCursor::new(0), end);
        state.cursor.set_char_range(Some(all));
        state.store(ctx, id);
    }
}

fn rename_object(document: &mut Document, id: ObjectId, name: &str, language: Language) {
    let Some(command) = document.history.scene().renaming(id, name) else {
        return;
    };
    if let Err(error) = document.execute(command) {
        alert::command_failure(language.cannot_rename(), &error, language);
    }
}

fn sections(scene: &Scene) -> Vec<(Section, Vec<ObjectId>)> {
    Section::ALL
        .into_iter()
        .map(|section| (section, rows(scene, section)))
        .collect()
}

fn rows(scene: &Scene, section: Section) -> Vec<ObjectId> {
    let in_section = |id: &&ObjectId| {
        scene
            .get(**id)
            .is_some_and(|object| Section::of(&object.construction) == section)
    };
    let order = scene.draw_order();
    match section {
        Section::Figures => order.iter().rev().filter(in_section).copied().collect(),
        Section::Parameters | Section::Cameras => {
            let mut ids: Vec<ObjectId> = order.iter().filter(in_section).copied().collect();
            ids.sort();
            ids
        }
    }
}

fn insertion(
    ui: &egui::Ui,
    figures: &[egui::Rect],
    movable: bool,
    style: &SceneStyle,
) -> Option<usize> {
    let pointer = ui.ctx().pointer_interact_pos()?;
    let visible = ui.clip_rect();
    if !movable || !visible.contains(pointer) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::NoDrop);
        return None;
    }
    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    let gap = gap(figures, pointer.y);
    let y = figures
        .get(gap)
        .map(|below| below.top())
        .or_else(|| figures.last().map(|above| above.bottom()));
    if let Some(y) = y {
        let x = visible.x_range().shrink(style.padding);
        ui.painter().hline(x, y, style.insertion);
    }
    let speed = edge_speed(visible.y_range(), pointer.y, style.row_height);
    if speed != 0.0 {
        let step = speed * EDGE_ROWS_PER_SECOND * style.row_height * ui.input(|i| i.stable_dt);
        ui.scroll_with_delta_animation(egui::vec2(0.0, step), egui::style::ScrollAnimation::none());
        ui.ctx().request_repaint();
    }
    Some(gap)
}

fn gap(figures: &[egui::Rect], y: f32) -> usize {
    figures.iter().filter(|rect| rect.center().y < y).count()
}

fn edge_speed(visible: egui::Rangef, y: f32, band: f32) -> f32 {
    let above = (visible.min + band - y) / band;
    let below = (y - (visible.max - band)) / band;
    if above > 0.0 {
        above.min(1.0)
    } else if below > 0.0 {
        -below.min(1.0)
    } else {
        0.0
    }
}

fn rearranged(figures: &[ObjectId], selection: &BTreeSet<ObjectId>, gap: usize) -> Vec<ObjectId> {
    let (above, below) = figures.split_at(gap.min(figures.len()));
    let mut list: Vec<ObjectId> = above
        .iter()
        .filter(|id| !selection.contains(id))
        .copied()
        .collect();
    list.extend(figures.iter().filter(|id| selection.contains(id)));
    list.extend(below.iter().filter(|id| !selection.contains(id)));
    list
}

fn move_selection(document: &mut Document, figures: &[ObjectId], gap: usize, language: Language) {
    let mut order = rearranged(figures, document.selection(), gap);
    order.reverse();
    let Some(command) = document.history.scene().arrange(&order) else {
        return;
    };
    if let Err(error) = document.execute(command) {
        alert::command_failure(language.cannot_reorder(), &error, language);
    }
}

fn dependents(scene: &Scene, selection: &BTreeSet<ObjectId>) -> BTreeSet<ObjectId> {
    let ids: Vec<ObjectId> = selection.iter().copied().collect();
    let mut dependents = scene.with_dependents(&ids).unwrap_or_default();
    dependents.retain(|id| !selection.contains(id));
    dependents
}

fn undefined(scene: &Scene, evaluated: &EvaluatedScene) -> BTreeSet<ObjectId> {
    scene
        .draw_order()
        .iter()
        .filter(|id| !evaluated.values.contains_key(id))
        .copied()
        .collect()
}

fn help(scene: &Scene, object: &Object, marks: Marks, language: Language) -> String {
    let names: Vec<String> = object
        .construction
        .dependencies()
        .iter()
        .filter_map(|id| scene.get(*id))
        .map(|dependency| plain_name(&dependency.name))
        .collect();
    let mut lines = Vec::new();
    if !names.is_empty() {
        lines.push(language.depends_on(&names));
    }
    if marks.dependent {
        lines.push(language.depends_on_selection().to_string());
    }
    lines.join("\n")
}

fn revealed(
    sections: &[(Section, Vec<ObjectId>)],
    selection: &BTreeSet<ObjectId>,
    seen: &BTreeSet<ObjectId>,
) -> Option<ObjectId> {
    sections
        .iter()
        .flat_map(|(_, ids)| ids)
        .find(|id| selection.contains(id) && !seen.contains(id))
        .copied()
}

fn head(ui: &mut egui::Ui, language: Language, style: &SceneStyle) -> bool {
    let size = egui::vec2(ui.available_width(), style.head_height);
    let strip = egui::Rect::from_min_size(ui.cursor().min, size);
    ui.painter().hline(
        strip.x_range(),
        strip.bottom() - 0.5,
        egui::Stroke::new(1.0, style.line),
    );
    let layout = egui::Layout::right_to_left(egui::Align::Center);
    ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.set_min_size(size);
        ui.add_space(style.head_padding);
        select_all_button(ui, language, style).clicked()
    })
    .inner
}

fn select_all_button(ui: &mut egui::Ui, language: Language, style: &SceneStyle) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::Vec2::splat(style.button), egui::Sense::click());
    let painter = ui.painter();
    if response.hovered() {
        painter.rect_filled(rect, style.corner_radius, style.hover);
    }
    let scale = style.icon_size / 20.0;
    let stroke = egui::Stroke::new(style.glyph_width, style.icon);
    for line in SELECT_ALL_ICON {
        let points = line
            .iter()
            .map(|(x, y)| rect.center() + egui::vec2(x - 10.0, y - 10.0) * scale)
            .collect();
        painter.add(egui::Shape::line(points, stroke));
    }
    let name = language.select_all();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    let shortcut = ui.ctx().format_shortcut(&tools::SELECT_ALL);
    response.on_hover_text(format!("{name} ({shortcut})"))
}

fn section_label(ui: &mut egui::Ui, text: &str, style: &SceneStyle) {
    ui.add_space(style.section_space);
    ui.horizontal(|ui| {
        ui.add_space(style.padding);
        let text = egui::RichText::new(text)
            .family(strong_family())
            .size(style.small_text)
            .color(style.muted);
        ui.add(egui::Label::new(text).truncate());
    });
    ui.add_space(style.section_gap);
}

fn row(
    ui: &mut egui::Ui,
    id: ObjectId,
    object: &Object,
    marks: Marks,
    editing: bool,
    language: Language,
    style: &SceneStyle,
) -> (egui::Response, egui::Rect) {
    let size = egui::vec2(ui.available_width(), style.row_height);
    let (_, rect) = ui.allocate_space(size);
    let sense = match Section::of(&object.construction) {
        Section::Figures => egui::Sense::click_and_drag(),
        Section::Parameters | Section::Cameras => egui::Sense::click(),
    };
    let response = ui.interact(rect, ui.make_persistent_id(id), sense);
    let (text, muted) = if marks.selected {
        (style.selected_text, style.selected_kind)
    } else {
        (style.text, style.muted)
    };
    let painter = ui.painter();
    let kind = painter.layout_no_wrap(
        language.kind(&object.construction).to_string(),
        egui::FontId::proportional(style.small_text),
        muted,
    );
    let kind_left = rect.right() - style.padding - kind.size().x;
    let mut name_right = kind_left - style.gap;
    let dot = egui::pos2(name_right - style.dot / 2.0, rect.center().y);
    if marks.dependent {
        name_right -= style.dot + style.gap;
    }
    let center = egui::pos2(
        rect.left() + style.padding + style.glyph / 2.0,
        rect.center().y,
    );
    let name_left = center.x + style.glyph / 2.0 + style.gap;
    let name_area =
        egui::Rect::from_x_y_ranges(name_left..=name_right.max(name_left), rect.y_range());
    if ui.is_rect_visible(rect) {
        let background = if marks.selected {
            style.selected
        } else {
            style.panel
        };
        let fill = if marks.selected {
            style.selected
        } else if response.hovered() {
            style.hover
        } else {
            egui::Color32::TRANSPARENT
        };
        painter.rect_filled(rect, egui::CornerRadius::ZERO, fill);
        let color = glyph_color(object, background, text);
        glyph(
            painter,
            center,
            Glyph::of(&object.construction),
            color,
            style,
        );
        if marks.dependent {
            painter.circle_filled(dot, style.dot / 2.0, style.dependent);
        }
        let top = |height: f32| rect.center().y - height / 2.0;
        if !editing {
            let name_color = if marks.undefined { muted } else { text };
            let font = egui::TextStyle::Body.resolve(ui.style());
            let mut job = name_job(&object.name, &TextFormat::simple(font, name_color));
            job.wrap = TextWrapping::truncate_at_width(name_area.width());
            let name = painter.layout_job(job);
            painter.galley(egui::pos2(name_left, top(name.size().y)), name, name_color);
        }
        painter.galley(egui::pos2(kind_left, top(kind.size().y)), kind, muted);
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::ListBoxOption,
            true,
            marks.selected,
            plain_name(&object.name),
        )
    });
    (response, name_area)
}

fn glyph_color(
    object: &Object,
    background: egui::Color32,
    fallback: egui::Color32,
) -> egui::Color32 {
    match object.style.color {
        Some(color) => {
            let color = egui::Color32::from_rgb(color.r, color.g, color.b);
            if contrast(color, background) >= MIN_CONTRAST {
                color
            } else {
                fallback
            }
        }
        None => fallback,
    }
}

fn contrast(first: egui::Color32, second: egui::Color32) -> f32 {
    let luminance = |color: egui::Color32| {
        let linear = egui::Rgba::from(color);
        0.2126 * linear.r() + 0.7152 * linear.g() + 0.0722 * linear.b()
    };
    let (a, b) = (luminance(first), luminance(second));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn glyph(
    painter: &egui::Painter,
    center: egui::Pos2,
    glyph: Glyph,
    color: egui::Color32,
    style: &SceneStyle,
) {
    let scale = style.glyph / 14.0;
    let at = |x: f32, y: f32| center + egui::vec2(x - 7.0, y - 7.0) * scale;
    let stroke = egui::Stroke::new(style.glyph_width, color);
    let line = |points: &[(f32, f32)]| {
        let points = points.iter().map(|(x, y)| at(*x, *y)).collect();
        painter.add(egui::Shape::line(points, stroke));
    };
    match glyph {
        Glyph::Parameter => {
            line(&[(2.0, 7.0), (12.0, 7.0)]);
            line(&[(5.0, 4.5), (5.0, 9.5)]);
            line(&[(9.5, 5.5), (9.5, 8.5)]);
        }
        Glyph::Camera => {
            line(&[(1.5, 4.5), (9.0, 4.5), (9.0, 9.5), (1.5, 9.5), (1.5, 4.5)]);
            line(&[(9.0, 6.3), (12.5, 4.5), (12.5, 9.5), (9.0, 7.7)]);
        }
        Glyph::Point => {
            painter.circle_filled(center, 2.7 * scale, color);
        }
        Glyph::Segment => line(&[(2.5, 11.5), (11.5, 2.5)]),
        Glyph::Circle => {
            painter.circle_stroke(center, 4.7 * scale, stroke);
        }
        Glyph::Curve => {
            for points in [
                [(1.5, 7.0), (3.5, 1.0), (5.5, 1.0), (7.0, 7.0)],
                [(7.0, 7.0), (8.5, 13.0), (10.5, 13.0), (12.5, 7.0)],
            ] {
                let points = points.map(|(x, y)| at(x, y));
                painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
                    points,
                    false,
                    egui::Color32::TRANSPARENT,
                    stroke,
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests;

use crate::alert;
use crate::document::Document;
use crate::drag;
use crate::language::Language;
use crate::names::{name_job, plain_name};
use crate::overlay::{self, Outline, SNAP_DISTANCE};
use crate::panels::viewport::{Placement, View};
use crate::theme::ViewportStyle;
use crate::tools;
use eframe::egui;
use std::collections::BTreeSet;
use zl_scene::{DVec2, ObjectId, Reorder};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Click {
    pub target: Option<ObjectId>,
    pub shift: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Action {
    Rename,
    Reorder(Reorder),
    Delete,
}

pub const ORDER_ACTIONS: [Reorder; 4] = [
    Reorder::Front,
    Reorder::Forward,
    Reorder::Backward,
    Reorder::Back,
];

pub fn show(ui: &egui::Ui, document: &Document, view: &View, style: &ViewportStyle) {
    let Some(evaluated) = document
        .viewport
        .evaluation(document.playback.time(), document.history.revision())
    else {
        return;
    };
    let scene = document.history.scene();
    let camera = scene.camera(evaluated);
    for id in document.selection() {
        if let Some(outline) = Outline::of(scene, evaluated, camera, *id) {
            overlay::halo(ui.painter(), outline, view.placement, style);
        }
    }
}

pub fn show_hovered(
    ui: &egui::Ui,
    document: &Document,
    view: &View,
    style: &ViewportStyle,
    id: ObjectId,
) {
    let Some(evaluated) = document
        .viewport
        .evaluation(document.playback.time(), document.history.revision())
    else {
        return;
    };
    let scene = document.history.scene();
    if let Some(outline) = Outline::of(scene, evaluated, scene.camera(evaluated), id) {
        overlay::hover(ui.painter(), outline, view.placement, style);
    }
}

pub fn interact(
    ui: &egui::Ui,
    document: &mut Document,
    view: &View,
    style: &ViewportStyle,
    language: Language,
) -> Option<ObjectId> {
    let shift = ui.input(|i| i.modifiers.shift);
    if moving(ui, document, view, language) {
        return None;
    }
    if marquee(ui, document, view, style, shift) {
        return None;
    }
    let target = pointed(ui, document, view, style, shift, language);
    if view.response.clicked() {
        apply(document, Click { target, shift });
    }
    if view.response.secondary_clicked() {
        let candidates = view
            .response
            .interact_pointer_pos()
            .and_then(|position| view.placement.pixel(position))
            .map(|pixel| under(document, pixel, view.placement))
            .unwrap_or_default();
        select_for_menu(document, &candidates);
    }
    match context_menu(document, view, language) {
        Some(Action::Rename) => return document.selection().first().copied(),
        Some(Action::Reorder(action)) => reorder(document, action, language),
        Some(Action::Delete) => delete(document, language),
        None => {}
    }
    None
}

fn select_for_menu(document: &mut Document, candidates: &[ObjectId]) {
    match grabbed(document.selection(), candidates) {
        Some(id) => {
            if !document.selection().contains(&id) {
                document.select_only(id);
            }
        }
        None => {
            document.clear_selection();
        }
    }
}

fn context_menu(document: &Document, view: &View, language: Language) -> Option<Action> {
    if document.selection().is_empty() {
        return None;
    }
    let ids: Vec<ObjectId> = document.selection().iter().copied().collect();
    let scene = document.history.scene();
    let mut chosen = None;
    view.response.context_menu(|ui| {
        let rename = egui::Button::new(language.rename());
        if ui.add_enabled(ids.len() == 1, rename).clicked() {
            chosen = Some(Action::Rename);
        }
        ui.separator();
        for action in ORDER_ACTIONS {
            let shortcut = ui.ctx().format_shortcut(&tools::reorder_shortcut(action));
            let button = egui::Button::new(language.reorder(action)).shortcut_text(shortcut);
            if ui
                .add_enabled(scene.reorder(&ids, action).is_some(), button)
                .clicked()
            {
                chosen = Some(Action::Reorder(action));
            }
        }
        ui.separator();
        let shortcut = ui.ctx().format_shortcut(&tools::DELETE);
        let button = egui::Button::new(language.delete()).shortcut_text(shortcut);
        if ui.add(button).clicked() {
            chosen = Some(Action::Delete);
        }
    });
    chosen
}

fn moving(ui: &egui::Ui, document: &mut Document, view: &View, language: Language) -> bool {
    let placement = view.placement;
    if view.response.drag_started() {
        let origin = ui
            .input(|i| i.pointer.press_origin())
            .and_then(|position| placement.pixel(position));
        if let Some(origin) = origin
            && let Some(object) = grabbed(document.selection(), &under(document, origin, placement))
            && drag::start(document, object, origin)
            && !document.selection().contains(&object)
        {
            document.select_only(object);
        }
    }
    if document.drag().is_none() {
        return false;
    }
    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    if let Some(pointer) = ui.input(|i| i.pointer.latest_pos()) {
        drag::update(
            document,
            placement,
            placement.canvas_pixel(pointer),
            language,
        );
    }
    if view.response.drag_stopped() {
        document.take_drag();
    }
    true
}

fn grabbed(selection: &BTreeSet<ObjectId>, candidates: &[ObjectId]) -> Option<ObjectId> {
    candidates
        .iter()
        .find(|id| selection.contains(id))
        .or(candidates.first())
        .copied()
}

fn marquee(
    ui: &egui::Ui,
    document: &mut Document,
    view: &View,
    style: &ViewportStyle,
    shift: bool,
) -> bool {
    let placement = view.placement;
    if view.response.drag_started() {
        let origin = ui
            .input(|i| i.pointer.press_origin())
            .and_then(|position| placement.pixel(position));
        if let Some(origin) = origin
            && under(document, origin, placement).is_empty()
        {
            document.start_marquee(origin);
        }
    }
    let Some(start) = document.marquee() else {
        return false;
    };
    let Some(pointer) = ui.input(|i| i.pointer.latest_pos()) else {
        return true;
    };
    let end = placement.canvas_pixel(pointer);
    let inside = show_marquee(ui, document, start, end, placement, style);
    if view.response.drag_stopped() {
        document.take_marquee();
        document.select_many(inside, shift);
    }
    true
}

fn under(document: &Document, pixel: DVec2, placement: Placement) -> Vec<ObjectId> {
    let Some(evaluated) = document
        .viewport
        .evaluation(document.playback.time(), document.history.revision())
    else {
        return Vec::new();
    };
    let tolerance = SNAP_DISTANCE * placement.point_size();
    document
        .history
        .scene()
        .objects_at(evaluated, pixel, tolerance)
}

fn show_marquee(
    ui: &egui::Ui,
    document: &Document,
    start: DVec2,
    end: DVec2,
    placement: Placement,
    style: &ViewportStyle,
) -> Vec<ObjectId> {
    let painter = ui.painter();
    let rect = egui::Rect::from_two_pos(placement.screen(start), placement.screen(end));
    painter.rect(
        rect,
        egui::CornerRadius::ZERO,
        style.selected,
        style.marquee,
        egui::StrokeKind::Inside,
    );
    let Some(evaluated) = document
        .viewport
        .evaluation(document.playback.time(), document.history.revision())
    else {
        return Vec::new();
    };
    let scene = document.history.scene();
    let camera = scene.camera(evaluated);
    let inside = scene.objects_in(evaluated, start, end);
    for id in &inside {
        if let Some(outline) = Outline::of(scene, evaluated, camera, *id) {
            overlay::hover(painter, outline, placement, style);
        }
    }
    inside
}

pub fn reorder(document: &mut Document, action: Reorder, language: Language) {
    let ids: Vec<ObjectId> = document.selection().iter().copied().collect();
    let Some(command) = document.history.scene().reorder(&ids, action) else {
        return;
    };
    if let Err(error) = document.execute(command) {
        alert::command_failure(language.cannot_reorder(), &error, language);
    }
}

pub fn delete(document: &mut Document, language: Language) {
    let removed = match document.removed_with_selection() {
        Ok(removed) => removed,
        Err(error) => {
            alert::command_failure(language.cannot_delete(), &error, language);
            return;
        }
    };
    let scene = document.history.scene();
    let name = |id: &ObjectId| scene.get(*id).map(|object| plain_name(&object.name));
    let selected: Vec<String> = document.selection().iter().filter_map(name).collect();
    let dependents: Vec<String> = removed
        .difference(document.selection())
        .filter_map(name)
        .collect();
    if !dependents.is_empty() && !alert::confirm_deletion(&selected, &dependents, language) {
        return;
    }
    if let Err(error) = document.delete_selection() {
        alert::command_failure(language.cannot_delete(), &error, language);
    }
}

fn pointed(
    ui: &egui::Ui,
    document: &Document,
    view: &View,
    style: &ViewportStyle,
    shift: bool,
    language: Language,
) -> Option<ObjectId> {
    let placement = view.placement;
    let pixel = view
        .response
        .hover_pos()
        .and_then(|position| placement.pixel(position))?;
    let scene = document.history.scene();
    let evaluated = document
        .viewport
        .evaluation(document.playback.time(), document.history.revision())?;
    let camera = scene.camera(evaluated);
    let tolerance = SNAP_DISTANCE * placement.point_size();
    let candidates = scene.objects_at(evaluated, pixel, tolerance);
    if let Some(object) = grabbed(document.selection(), &candidates)
        && drag::can_move(scene, document.selection(), object)
    {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
    let target = chosen(document.selection(), &candidates, shift)?;
    if let Some(outline) = Outline::of(scene, evaluated, camera, target) {
        overlay::hover(ui.painter(), outline, placement, style);
    }
    if let Some(object) = scene.get(target) {
        let font = egui::TextStyle::Body.resolve(ui.style());
        let format = egui::TextFormat::simple(font, egui::Color32::PLACEHOLDER);
        let mut label = name_job(&object.name, &format);
        let kind = format!(" ({})", language.kind(&object.construction));
        label.append(&kind, 0.0, format);
        let _ = view.response.clone().on_hover_text_at_pointer(label);
    }
    Some(target)
}

fn chosen(
    selection: &BTreeSet<ObjectId>,
    candidates: &[ObjectId],
    shift: bool,
) -> Option<ObjectId> {
    let first = *candidates.first()?;
    if shift || selection.len() != 1 {
        return Some(first);
    }
    let Some(current) = selection.first() else {
        return Some(first);
    };
    match candidates.iter().position(|id| id == current) {
        Some(index) => Some(candidates[(index + 1) % candidates.len()]),
        None => Some(first),
    }
}

pub fn apply(document: &mut Document, click: Click) {
    match (click.target, click.shift) {
        (Some(id), false) => document.select_only(id),
        (Some(id), true) => document.toggle_selected(id),
        (None, false) => {
            document.clear_selection();
        }
        (None, true) => {}
    }
}

#[cfg(test)]
mod tests;

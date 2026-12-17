use crate::panels::viewport::Placement;
use crate::theme::ViewportStyle;
use eframe::egui;
use zl_scene::{Camera, Canvas, DVec2, EvaluatedScene, ObjectId, ObjectValue, Scene};

pub const SNAP_DISTANCE: f64 = 8.0;

#[derive(Clone, PartialEq, Debug)]
pub enum Outline {
    Point { center: DVec2, radius: f64 },
    Line { line: Line, width: f64 },
    Curve { pieces: Vec<Vec<DVec2>>, width: f64 },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Line {
    Segment { start: DVec2, end: DVec2 },
    Circle { center: DVec2, radius: f64 },
}

impl Outline {
    pub fn of(
        scene: &Scene,
        evaluated: &EvaluatedScene,
        camera: Camera,
        id: ObjectId,
    ) -> Option<Outline> {
        if !scene.is_selectable(evaluated, id) {
            return None;
        }
        let style = scene.get(id)?.style;
        let value = evaluated.values.get(&id)?;
        let canvas = scene.canvas();
        match value {
            ObjectValue::Point(position) => Some(Outline::Point {
                center: camera.to_canvas(*position, &canvas)?,
                radius: style.point_radius,
            }),
            ObjectValue::Segment { .. } | ObjectValue::Circle { .. } => Some(Outline::Line {
                line: Line::of(value, camera, &canvas)?,
                width: style.width,
            }),
            ObjectValue::Curve(_) => Some(Outline::Curve {
                pieces: scene.traced(evaluated, id)?,
                width: style.width,
            }),
            ObjectValue::Number(_) | ObjectValue::Camera { .. } => None,
        }
    }
}

impl Line {
    pub fn of(value: &ObjectValue, camera: Camera, canvas: &Canvas) -> Option<Line> {
        match value {
            ObjectValue::Segment { start, end } => Some(Line::Segment {
                start: camera.to_canvas(*start, canvas)?,
                end: camera.to_canvas(*end, canvas)?,
            }),
            ObjectValue::Circle { center, radius } => Some(Line::Circle {
                center: camera.to_canvas(*center, canvas)?,
                radius: radius * camera.scale()?,
            }),
            ObjectValue::Number(_)
            | ObjectValue::Point(_)
            | ObjectValue::Curve(_)
            | ObjectValue::Camera { .. } => None,
        }
    }
}

pub fn hover(
    painter: &egui::Painter,
    outline: Outline,
    placement: Placement,
    style: &ViewportStyle,
) {
    match outline {
        Outline::Point { center, radius } => {
            painter.circle_stroke(
                placement.screen(center),
                (radius / placement.point_size()) as f32 + style.highlight_gap,
                style.highlight,
            );
        }
        Outline::Line { line, .. } => stroke(painter, line, placement, style.highlight),
        Outline::Curve { pieces, .. } => polyline(painter, &pieces, placement, style.highlight),
    }
}

pub fn halo(
    painter: &egui::Painter,
    outline: Outline,
    placement: Placement,
    style: &ViewportStyle,
) {
    match outline {
        Outline::Point { center, radius } => {
            painter.circle_filled(
                placement.screen(center),
                (radius / placement.point_size()) as f32 + 2.0 * style.highlight_gap,
                style.selected,
            );
        }
        Outline::Line { line, width } => {
            let width = (width / placement.point_size()) as f32 + 2.0 * style.highlight_gap;
            stroke(
                painter,
                line,
                placement,
                egui::Stroke::new(width, style.selected),
            );
        }
        Outline::Curve { pieces, width } => {
            let width = (width / placement.point_size()) as f32 + 2.0 * style.highlight_gap;
            polyline(
                painter,
                &pieces,
                placement,
                egui::Stroke::new(width, style.selected),
            );
        }
    }
}

fn polyline(
    painter: &egui::Painter,
    pieces: &[Vec<DVec2>],
    placement: Placement,
    stroke: egui::Stroke,
) {
    for piece in pieces {
        let points = piece.iter().map(|pixel| placement.screen(*pixel)).collect();
        painter.add(egui::Shape::line(points, stroke));
    }
}

fn stroke(painter: &egui::Painter, line: Line, placement: Placement, stroke: egui::Stroke) {
    match line {
        Line::Segment { start, end } => {
            painter.line_segment([placement.screen(start), placement.screen(end)], stroke);
        }
        Line::Circle { center, radius } => {
            painter.circle_stroke(
                placement.screen(center),
                (radius / placement.point_size()) as f32,
                stroke,
            );
        }
    }
}

#[cfg(test)]
mod tests;

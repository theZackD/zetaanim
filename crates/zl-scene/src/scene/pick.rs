use super::{EvaluatedScene, Scene};
use crate::draw::{circle_is_drawn, clip_segment, drawn_radius, drawn_width, segment_parameter};
use crate::{Camera, Canvas, ObjectId, ObjectStyle, ObjectValue};
use glam::DVec2;
use kurbo::Rect;
use std::cmp::Ordering;

impl Scene {
    pub fn nearest_point(
        &self,
        evaluated: &EvaluatedScene,
        pixel: DVec2,
        tolerance: f64,
    ) -> Option<ObjectId> {
        let camera = self.camera(evaluated);
        let mut nearest: Option<(ObjectId, f64)> = None;
        for id in self.order.iter().rev() {
            let (Some(value), Some(object)) = (evaluated.values.get(id), self.objects.get(id))
            else {
                continue;
            };
            let Some(distance) = point_distance(value, &object.style, camera, &self.canvas, pixel)
            else {
                continue;
            };
            if distance <= tolerance && nearest.is_none_or(|(_, best)| distance < best) {
                nearest = Some((*id, distance));
            }
        }
        nearest.map(|(id, _)| id)
    }

    pub fn objects_at(
        &self,
        evaluated: &EvaluatedScene,
        pixel: DVec2,
        tolerance: f64,
    ) -> Vec<ObjectId> {
        let camera = self.camera(evaluated);
        let mut points = Vec::new();
        let mut lines = Vec::new();
        for (rank, id) in self.order.iter().rev().enumerate() {
            let (Some(value), Some(object)) = (evaluated.values.get(id), self.objects.get(id))
            else {
                continue;
            };
            if let Some(distance) =
                point_distance(value, &object.style, camera, &self.canvas, pixel)
                && distance <= tolerance
            {
                points.push((distance, rank, *id));
            }
            if let Some((_, distance)) = line_hit(value, &object.style, camera, &self.canvas, pixel)
                && distance <= tolerance
            {
                lines.push((distance, rank, *id));
            }
        }
        points.sort_by(nearest_then_highest);
        lines.sort_by(nearest_then_highest);
        let mut ids = Vec::new();
        for (_, _, id) in points.into_iter().chain(lines) {
            ids.push(id);
        }
        ids
    }

    pub fn objects_in(
        &self,
        evaluated: &EvaluatedScene,
        corner: DVec2,
        opposite: DVec2,
    ) -> Vec<ObjectId> {
        let camera = self.camera(evaluated);
        let area = Rect::from_points((corner.x, corner.y), (opposite.x, opposite.y));
        let mut ids = Vec::new();
        for id in &self.order {
            let (Some(value), Some(object)) = (evaluated.values.get(id), self.objects.get(id))
            else {
                continue;
            };
            if touches(value, &object.style, camera, &self.canvas, area) {
                ids.push(*id);
            }
        }
        ids
    }

    pub fn project_on(
        &self,
        evaluated: &EvaluatedScene,
        object: ObjectId,
        pixel: DVec2,
    ) -> Option<f64> {
        let camera = self.camera(evaluated);
        match evaluated.values.get(&object)? {
            ObjectValue::Segment { start, end } => Some(segment_parameter(
                pixel,
                camera.to_canvas(*start, &self.canvas)?,
                camera.to_canvas(*end, &self.canvas)?,
            )),
            ObjectValue::Circle { center, .. } => {
                Some(angle_at(camera.to_canvas(*center, &self.canvas)?, pixel))
            }
            ObjectValue::Number(_)
            | ObjectValue::Point(_)
            | ObjectValue::Curve { .. }
            | ObjectValue::Camera { .. } => None,
        }
    }

    pub fn is_selectable(&self, evaluated: &EvaluatedScene, id: ObjectId) -> bool {
        let (Some(value), Some(object)) = (evaluated.values.get(&id), self.objects.get(&id)) else {
            return false;
        };
        is_drawn(value, &object.style, self.camera(evaluated), &self.canvas)
    }

    pub fn selectable(&self, evaluated: &EvaluatedScene) -> Vec<ObjectId> {
        let mut ids = Vec::new();
        for id in &self.order {
            if self.is_selectable(evaluated, *id) {
                ids.push(*id);
            }
        }
        ids
    }

    pub fn nearest_line(
        &self,
        evaluated: &EvaluatedScene,
        pixel: DVec2,
        tolerance: f64,
    ) -> Option<(ObjectId, f64)> {
        let camera = self.camera(evaluated);
        let mut nearest: Option<(ObjectId, f64, f64)> = None;
        for id in self.order.iter().rev() {
            let (Some(value), Some(object)) = (evaluated.values.get(id), self.objects.get(id))
            else {
                continue;
            };
            let Some((parameter, distance)) =
                line_hit(value, &object.style, camera, &self.canvas, pixel)
            else {
                continue;
            };
            if distance <= tolerance && nearest.is_none_or(|(_, _, best)| distance < best) {
                nearest = Some((*id, parameter, distance));
            }
        }
        nearest.map(|(id, parameter, _)| (id, parameter))
    }
}

fn angle_at(center: DVec2, pixel: DVec2) -> f64 {
    f64::atan2(center.y - pixel.y, pixel.x - center.x)
}

fn nearest_then_highest(a: &(f64, usize, ObjectId), b: &(f64, usize, ObjectId)) -> Ordering {
    a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))
}

fn point_distance(
    value: &ObjectValue,
    style: &ObjectStyle,
    camera: Camera,
    canvas: &Canvas,
    pixel: DVec2,
) -> Option<f64> {
    match value {
        ObjectValue::Point(position) => {
            let radius = drawn_radius(style.point_radius)?;
            let center = camera.to_canvas(*position, canvas)?;
            Some((center.distance(pixel) - radius).max(0.0))
        }
        ObjectValue::Number(_)
        | ObjectValue::Segment { .. }
        | ObjectValue::Circle { .. }
        | ObjectValue::Curve { .. }
        | ObjectValue::Camera { .. } => None,
    }
}

fn touches(
    value: &ObjectValue,
    style: &ObjectStyle,
    camera: Camera,
    canvas: &Canvas,
    area: Rect,
) -> bool {
    match value {
        ObjectValue::Point(position) => {
            drawn_radius(style.point_radius).is_some()
                && camera.to_canvas(*position, canvas).is_some_and(|center| {
                    (area.x0..=area.x1).contains(&center.x)
                        && (area.y0..=area.y1).contains(&center.y)
                })
        }
        ObjectValue::Segment { start, end } => {
            let (Some(a), Some(b)) = (
                camera.to_canvas(*start, canvas),
                camera.to_canvas(*end, canvas),
            ) else {
                return false;
            };
            drawn_width(style).is_some() && clip_segment(a, b, area).is_some()
        }
        ObjectValue::Circle { center, radius } => {
            let (Some(c), Some(scale)) = (camera.to_canvas(*center, canvas), camera.scale()) else {
                return false;
            };
            let r = radius * scale;
            if !circle_is_drawn(style, r) {
                return false;
            }
            let nearest = DVec2::new(c.x.clamp(area.x0, area.x1), c.y.clamp(area.y0, area.y1));
            let farthest = DVec2::new(
                if c.x - area.x0 > area.x1 - c.x {
                    area.x0
                } else {
                    area.x1
                },
                if c.y - area.y0 > area.y1 - c.y {
                    area.y0
                } else {
                    area.y1
                },
            );
            c.distance(nearest) <= r && (style.fill.is_some() || r <= c.distance(farthest))
        }
        ObjectValue::Number(_) | ObjectValue::Curve { .. } | ObjectValue::Camera { .. } => false,
    }
}

fn is_drawn(value: &ObjectValue, style: &ObjectStyle, camera: Camera, canvas: &Canvas) -> bool {
    match value {
        ObjectValue::Point(position) => {
            drawn_radius(style.point_radius).is_some()
                && camera.to_canvas(*position, canvas).is_some()
        }
        ObjectValue::Segment { start, end } => {
            drawn_width(style).is_some()
                && camera.to_canvas(*start, canvas).is_some()
                && camera.to_canvas(*end, canvas).is_some()
        }
        ObjectValue::Circle { center, radius } => {
            camera
                .scale()
                .is_some_and(|scale| circle_is_drawn(style, radius * scale))
                && camera.to_canvas(*center, canvas).is_some()
        }
        ObjectValue::Number(_) | ObjectValue::Curve { .. } | ObjectValue::Camera { .. } => false,
    }
}

fn line_hit(
    value: &ObjectValue,
    style: &ObjectStyle,
    camera: Camera,
    canvas: &Canvas,
    pixel: DVec2,
) -> Option<(f64, f64)> {
    match value {
        ObjectValue::Segment { start, end } => {
            let half = drawn_width(style)? / 2.0;
            let a = camera.to_canvas(*start, canvas)?;
            let b = camera.to_canvas(*end, canvas)?;
            let t = segment_parameter(pixel, a, b);
            let distance = (pixel.distance(a + (b - a) * t) - half).max(0.0);
            Some((t, distance))
        }
        ObjectValue::Circle { center, radius } => {
            let r = radius * camera.scale()?;
            if !circle_is_drawn(style, r) {
                return None;
            }
            let half = drawn_width(style).map_or(0.0, |width| width / 2.0);
            let c = camera.to_canvas(*center, canvas)?;
            let distance = ((pixel.distance(c) - r).abs() - half).max(0.0);
            Some((angle_at(c, pixel), distance))
        }
        ObjectValue::Number(_)
        | ObjectValue::Point(_)
        | ObjectValue::Curve { .. }
        | ObjectValue::Camera { .. } => None,
    }
}

#[cfg(test)]
mod tests;

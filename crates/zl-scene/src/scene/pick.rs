use super::{EvaluatedScene, Scene, context};
use crate::draw::{
    Traced, circle_is_drawn, clip_segment, drawn_pieces, drawn_radius, drawn_width, sample_pieces,
    segment_parameter, stroke_margin, visible_area,
};
use crate::{
    Camera, Canvas, Construction, CurveShape, EvalContext, Expr, ObjectId, ObjectStyle,
    ObjectValue, Value,
};
use glam::{DVec2, DVec3};
use kurbo::Rect;
use std::cmp::Ordering;
use std::f64::consts::TAU;

const SEARCH_STEPS: u32 = 40;
const DIFFERENCE_STEP: f64 = 1e-6;

#[derive(Clone, Copy, Debug)]
struct Chord {
    from: Traced,
    to: Traced,
    guess: f64,
    distance: f64,
}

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
        let mut ctx = context(evaluated);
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
            if let Some((_, distance)) =
                line_hit(value, &object.style, camera, &self.canvas, &mut ctx, pixel)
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
        let mut ctx = context(evaluated);
        let mut ids = Vec::new();
        for id in &self.order {
            let (Some(value), Some(object)) = (evaluated.values.get(id), self.objects.get(id))
            else {
                continue;
            };
            if touches(value, &object.style, camera, &self.canvas, &mut ctx, area) {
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
        previous: f64,
        tolerance: f64,
    ) -> Option<f64> {
        let camera = self.camera(evaluated);
        match evaluated.values.get(&object)? {
            ObjectValue::Segment { start, end } => Some(segment_parameter(
                pixel,
                camera.to_canvas(*start, &self.canvas)?,
                camera.to_canvas(*end, &self.canvas)?,
            )),
            ObjectValue::Circle { center, .. } => {
                let angle = angle_at(camera.to_canvas(*center, &self.canvas)?, pixel);
                Some(angle + TAU * ((previous - angle) / TAU).round())
            }
            ObjectValue::Curve(curve) => {
                let margin = self
                    .objects
                    .get(&object)
                    .and_then(|target| drawn_width(&target.style))
                    .map_or(0.0, stroke_margin);
                let mut ctx = context(evaluated);
                let traced = sample_pieces(curve, &camera, &self.canvas, &mut ctx, margin);
                let chords = closest_chords(&traced, pixel, visible_area(&self.canvas, margin));
                let chord = continuing(&chords, previous, tolerance)?;
                Some(refine(curve, camera, &self.canvas, &mut ctx, pixel, chord).0)
            }
            ObjectValue::Number(_) | ObjectValue::Point(_) | ObjectValue::Camera { .. } => None,
        }
    }

    pub fn point_on(
        &self,
        evaluated: &EvaluatedScene,
        object: ObjectId,
        parameter: f64,
    ) -> Option<DVec3> {
        let point = Construction::PointOn {
            object,
            parameter: Expr::Constant(Value::Real(parameter)),
        };
        match point.evaluate(&mut context(evaluated))? {
            ObjectValue::Point(position) => Some(position),
            ObjectValue::Number(_)
            | ObjectValue::Segment { .. }
            | ObjectValue::Circle { .. }
            | ObjectValue::Curve(_)
            | ObjectValue::Camera { .. } => None,
        }
    }

    pub fn parameter_scale(
        &self,
        evaluated: &EvaluatedScene,
        object: ObjectId,
        parameter: f64,
    ) -> Option<f64> {
        let camera = self.camera(evaluated);
        match evaluated.values.get(&object)? {
            ObjectValue::Segment { start, end } => Some(
                camera
                    .to_canvas(*start, &self.canvas)?
                    .distance(camera.to_canvas(*end, &self.canvas)?),
            ),
            ObjectValue::Circle { radius, .. } => Some(radius * camera.scale()?),
            ObjectValue::Curve(curve) => {
                let t = parameter.max(curve.from).min(curve.to);
                let step = (curve.to - curve.from) * DIFFERENCE_STEP;
                let (low, high) = ((t - step).max(curve.from), (t + step).min(curve.to));
                let mut ctx = context(evaluated);
                let mut pixel = |t: f64| {
                    curve
                        .point(&mut ctx, t)
                        .and_then(|position| camera.to_canvas(position, &self.canvas))
                };
                let (a, b) = (pixel(low)?, pixel(high)?);
                Some(a.distance(b) / (high - low))
            }
            ObjectValue::Number(_) | ObjectValue::Point(_) | ObjectValue::Camera { .. } => None,
        }
    }

    pub fn traced(&self, evaluated: &EvaluatedScene, id: ObjectId) -> Option<Vec<Vec<DVec2>>> {
        let style = &self.objects.get(&id)?.style;
        match evaluated.values.get(&id)? {
            ObjectValue::Curve(curve) => Some(drawn_curve(
                curve,
                style,
                self.camera(evaluated),
                &self.canvas,
                &mut context(evaluated),
            )),
            ObjectValue::Number(_)
            | ObjectValue::Point(_)
            | ObjectValue::Segment { .. }
            | ObjectValue::Circle { .. }
            | ObjectValue::Camera { .. } => None,
        }
    }

    pub fn is_selectable(&self, evaluated: &EvaluatedScene, id: ObjectId) -> bool {
        self.drawn(evaluated, id, &mut context(evaluated))
    }

    pub fn selectable(&self, evaluated: &EvaluatedScene) -> Vec<ObjectId> {
        let mut ctx = context(evaluated);
        self.order
            .iter()
            .copied()
            .filter(|id| self.drawn(evaluated, *id, &mut ctx))
            .collect()
    }

    fn drawn(&self, evaluated: &EvaluatedScene, id: ObjectId, ctx: &mut EvalContext) -> bool {
        let (Some(value), Some(object)) = (evaluated.values.get(&id), self.objects.get(&id)) else {
            return false;
        };
        is_drawn(
            value,
            &object.style,
            self.camera(evaluated),
            &self.canvas,
            ctx,
        )
    }

    pub fn nearest_line(
        &self,
        evaluated: &EvaluatedScene,
        pixel: DVec2,
        tolerance: f64,
    ) -> Option<(ObjectId, f64)> {
        let camera = self.camera(evaluated);
        let mut ctx = context(evaluated);
        let mut nearest: Option<(ObjectId, f64, f64)> = None;
        for id in self.order.iter().rev() {
            let (Some(value), Some(object)) = (evaluated.values.get(id), self.objects.get(id))
            else {
                continue;
            };
            let Some((parameter, distance)) =
                line_hit(value, &object.style, camera, &self.canvas, &mut ctx, pixel)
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
        | ObjectValue::Curve(_)
        | ObjectValue::Camera { .. } => None,
    }
}

fn touches(
    value: &ObjectValue,
    style: &ObjectStyle,
    camera: Camera,
    canvas: &Canvas,
    ctx: &mut EvalContext,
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
        ObjectValue::Curve(curve) => {
            drawn_curve(curve, style, camera, canvas, ctx)
                .iter()
                .any(|piece| {
                    piece
                        .windows(2)
                        .any(|pair| clip_segment(pair[0], pair[1], area).is_some())
                })
        }
        ObjectValue::Number(_) | ObjectValue::Camera { .. } => false,
    }
}

fn is_drawn(
    value: &ObjectValue,
    style: &ObjectStyle,
    camera: Camera,
    canvas: &Canvas,
    ctx: &mut EvalContext,
) -> bool {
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
        ObjectValue::Curve(curve) => !drawn_curve(curve, style, camera, canvas, ctx).is_empty(),
        ObjectValue::Number(_) | ObjectValue::Camera { .. } => false,
    }
}

fn drawn_curve(
    curve: &CurveShape,
    style: &ObjectStyle,
    camera: Camera,
    canvas: &Canvas,
    ctx: &mut EvalContext,
) -> Vec<Vec<DVec2>> {
    let Some(margin) = drawn_width(style).map(stroke_margin) else {
        return Vec::new();
    };
    drawn_pieces(
        &sample_pieces(curve, &camera, canvas, ctx, margin),
        canvas,
        margin,
    )
}

fn line_hit(
    value: &ObjectValue,
    style: &ObjectStyle,
    camera: Camera,
    canvas: &Canvas,
    ctx: &mut EvalContext,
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
        ObjectValue::Curve(curve) => {
            let width = drawn_width(style)?;
            let margin = stroke_margin(width);
            let traced = sample_pieces(curve, &camera, canvas, ctx, margin);
            let chord = nearest(&closest_chords(
                &traced,
                pixel,
                visible_area(canvas, margin),
            ))?;
            let (t, distance) = refine(curve, camera, canvas, ctx, pixel, chord);
            Some((t, (distance - width / 2.0).max(0.0)))
        }
        ObjectValue::Number(_) | ObjectValue::Point(_) | ObjectValue::Camera { .. } => None,
    }
}

fn closest_chords(traced: &[Vec<Traced>], pixel: DVec2, area: Rect) -> Vec<Chord> {
    let mut closest = Vec::new();
    for piece in traced {
        let chords: Vec<Chord> = piece
            .windows(2)
            .map(|pair| chord(pair[0], pair[1], pixel))
            .collect();
        let distance = |k: Option<usize>| {
            k.and_then(|k| chords.get(k))
                .map_or(f64::INFINITY, |chord| chord.distance)
        };
        for (k, chord) in chords.iter().enumerate() {
            if chord.distance <= distance(k.checked_sub(1))
                && chord.distance <= distance(Some(k + 1))
                && clip_segment(chord.from.pixel, chord.to.pixel, area).is_some()
            {
                closest.push(*chord);
            }
        }
    }
    closest
}

fn chord(from: Traced, to: Traced, pixel: DVec2) -> Chord {
    let s = segment_parameter(pixel, from.pixel, to.pixel);
    Chord {
        from,
        to,
        guess: from.t + s * (to.t - from.t),
        distance: pixel.distance(from.pixel.lerp(to.pixel, s)),
    }
}

fn nearest(chords: &[Chord]) -> Option<Chord> {
    chords
        .iter()
        .copied()
        .min_by(|a, b| a.distance.total_cmp(&b.distance))
}

fn continuing(chords: &[Chord], previous: f64, tolerance: f64) -> Option<Chord> {
    chords
        .iter()
        .copied()
        .filter(|chord| chord.distance <= tolerance)
        .min_by(|a, b| {
            (a.guess - previous)
                .abs()
                .total_cmp(&(b.guess - previous).abs())
        })
        .or_else(|| nearest(chords))
}

fn refine(
    curve: &CurveShape,
    camera: Camera,
    canvas: &Canvas,
    ctx: &mut EvalContext,
    pixel: DVec2,
    chord: Chord,
) -> (f64, f64) {
    let mut distance = |t: f64| {
        curve
            .point(ctx, t)
            .and_then(|position| camera.to_canvas(position, canvas))
            .map_or(f64::INFINITY, |reached| reached.distance(pixel))
    };
    let (mut low, mut high) = (chord.from.t, chord.to.t);
    for _ in 0..SEARCH_STEPS {
        let third = (high - low) / 3.0;
        if distance(low + third) <= distance(high - third) {
            high -= third;
        } else {
            low += third;
        }
    }
    let middle = (low + high) / 2.0;
    let mut best = (middle, distance(middle));
    for end in [chord.from, chord.to] {
        let reached = pixel.distance(end.pixel);
        if reached < best.1 {
            best = (end.t, reached);
        }
    }
    best
}

#[cfg(test)]
mod tests;

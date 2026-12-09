use glam::{DVec2, DVec3};
use kurbo::{BezPath, Circle, Line, Rect, Shape};
use zl_primitives::{COORDINATE_LIMIT, Color, Dash, MITER_LIMIT, Primitive, Stroke, Style};

use crate::{
    Camera, Canvas, Construction, EvalContext, LineStyle, Object, ObjectStyle, ObjectValue, Value,
};

const TOLERANCE: f64 = 0.1;
const GRID: u32 = 64;
const OFFSET: f64 = 0.381966;
const MAX_DEPTH: u32 = 10;
const EDGE_DEPTH: u32 = 50;
const JUMP_RATIO: f64 = 0.99;

#[derive(Clone, Copy)]
struct Sample {
    t: f64,
    point: Option<DVec2>,
}

struct Sampler<'a> {
    construction: &'a Construction,
    ctx: &'a mut EvalContext,
    camera: &'a Camera,
    canvas: &'a Canvas,
    margin: f64,
    pieces: Vec<Vec<DVec2>>,
    current: Vec<DVec2>,
}

impl Sampler<'_> {
    fn sample(&mut self, t: f64) -> Sample {
        let point = sample_point(self.construction, self.ctx, t)
            .and_then(|p| self.camera.to_canvas(p, self.canvas));
        Sample { t, point }
    }

    fn emit(&mut self, point: Option<DVec2>) {
        match point {
            Some(p) => self.current.push(p),
            None => {
                let piece = std::mem::take(&mut self.current);
                if piece.len() >= 2 {
                    self.pieces.push(piece);
                }
            }
        }
    }

    fn off_screen(&self, a: DVec2, m: DVec2, b: DVec2) -> bool {
        let low = a.min(m).min(b);
        let high = a.max(m).max(b);
        let area = visible_area(self.canvas, self.margin);

        high.x < area.x0 || high.y < area.y0 || low.x > area.x1 || low.y > area.y1
    }

    fn refine(&mut self, a: Sample, m: Sample, b: Sample, depth: u32) {
        if depth >= EDGE_DEPTH || m.t == a.t || m.t == b.t {
            self.emit(m.point);
            self.emit(b.point);
            return;
        }
        if let (Some(pa), Some(pm), Some(pb)) = (a.point, m.point, b.point)
            && self.off_screen(pa, pm, pb)
        {
            self.emit(b.point);
            return;
        }
        let q1 = self.sample((a.t + m.t) / 2.0);
        let q3 = self.sample((m.t + b.t) / 2.0);

        if a.point.is_none()
            && b.point.is_none()
            && m.point.is_none()
            && q1.point.is_none()
            && q3.point.is_none()
        {
            self.emit(None);
            return;
        }

        if let (Some(pa), Some(pm), Some(pb), Some(pq1), Some(pq3)) =
            (a.point, m.point, b.point, q1.point, q3.point)
        {
            if distance_to_segment(pq1, pa, pb) <= TOLERANCE
                && distance_to_segment(pm, pa, pb) <= TOLERANCE
                && distance_to_segment(pq3, pa, pb) <= TOLERANCE
                && !is_jump(pa, pq1, pm, pq3, pb)
            {
                self.emit(b.point);
                return;
            } else if depth >= MAX_DEPTH {
                if is_jump(pa, pq1, pm, pq3, pb) {
                    self.emit(None);
                } else {
                    self.emit(m.point);
                }
                self.emit(b.point);
                return;
            }
        }

        self.refine(a, q1, m, depth + 1);
        self.refine(m, q3, b, depth + 1);
    }
}

fn dash(line: LineStyle, width: f64) -> Option<Dash> {
    match line {
        LineStyle::Solid => None,
        LineStyle::Dashed => Some(Dash {
            on: 4.0 * width,
            off: 3.0 * width,
        }),
        LineStyle::Dotted => Some(Dash {
            on: width,
            off: 2.0 * width,
        }),
    }
}

fn stroke(style: &ObjectStyle, color: Color) -> Option<Stroke> {
    let width = drawn_width(style)?;
    Some(Stroke {
        color,
        width,
        dash: dash(style.line, width),
    })
}

pub(crate) fn drawn_radius(radius: f64) -> Option<f64> {
    (radius > 0.0 && radius <= COORDINATE_LIMIT).then_some(radius)
}

pub(crate) fn drawn_width(style: &ObjectStyle) -> Option<f64> {
    (style.width > 0.0 && style.width <= COORDINATE_LIMIT).then_some(style.width)
}

pub(crate) fn circle_is_drawn(style: &ObjectStyle, radius: f64) -> bool {
    drawn_radius(radius).is_some() && (style.fill.is_some() || drawn_width(style).is_some())
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum Genre {
    Hidden,
    Surface,
    Line,
    Point,
}

pub(crate) fn genre(object: &Object) -> Genre {
    match &object.construction {
        Construction::Number { .. } | Construction::Camera { .. } => Genre::Hidden,
        Construction::Circle { .. } if object.style.fill.is_some() => Genre::Surface,
        Construction::Segment { .. }
        | Construction::Circle { .. }
        | Construction::Graph { .. }
        | Construction::Curve { .. } => Genre::Line,
        Construction::Point { .. } | Construction::PointOn { .. } => Genre::Point,
    }
}

pub(crate) fn object_primitive(
    object: &Object,
    value: &ObjectValue,
    camera: &Camera,
    canvas: &Canvas,
    ctx: &mut EvalContext,
) -> Option<Primitive> {
    let style = &object.style;
    let scale = camera.scale()?;
    let color = style.color.unwrap_or(canvas.foreground);
    match value {
        ObjectValue::Number(_) | ObjectValue::Camera { .. } => None,
        ObjectValue::Point(p) => {
            let center = camera.to_canvas(*p, canvas)?;
            let radius = drawn_radius(style.point_radius)?;
            let path = Circle::new((center.x, center.y), radius).to_path(TOLERANCE);
            Some(Primitive::Path {
                path,
                style: Style {
                    stroke: None,
                    fill: Some(color),
                },
            })
        }

        ObjectValue::Segment { start, end } => {
            let s = camera.to_canvas(*start, canvas)?;
            let e = camera.to_canvas(*end, canvas)?;
            let stroke = stroke(style, color)?;
            let (enter, exit) =
                clip_segment(s, e, visible_area(canvas, MITER_LIMIT * stroke.width / 2.0))?;
            let (s, e) = (s.lerp(e, enter), s.lerp(e, exit));
            let path = Line::new((s.x, s.y), (e.x, e.y)).to_path(TOLERANCE);
            Some(Primitive::Path {
                path,
                style: Style {
                    stroke: Some(stroke),
                    fill: None,
                },
            })
        }

        ObjectValue::Circle { center, radius } => {
            let c = camera.to_canvas(*center, canvas)?;
            let r = radius * scale;
            if !circle_is_drawn(style, r) {
                return None;
            }
            let stroke = stroke(style, color);
            Some(Primitive::Path {
                path: Circle::new((c.x, c.y), r).to_path(TOLERANCE),
                style: Style {
                    stroke,
                    fill: style.fill,
                },
            })
        }

        ObjectValue::Curve { from, to } => {
            let stroke = stroke(style, color)?;
            let margin = MITER_LIMIT * stroke.width / 2.0;
            let sampled = sample_pieces(
                &object.construction,
                *from,
                *to,
                camera,
                canvas,
                ctx,
                margin,
            );
            let pieces = clip_pieces(&sampled, visible_area(canvas, margin));
            if pieces.is_empty() {
                return None;
            }
            let mut path = BezPath::new();
            for piece in &pieces {
                path.move_to((piece[0].x, piece[0].y));
                for p in &piece[1..] {
                    path.line_to((p.x, p.y));
                }
            }
            Some(Primitive::Path {
                path,
                style: Style {
                    stroke: Some(stroke),
                    fill: None,
                },
            })
        }
    }
}

fn sample_point(construction: &Construction, ctx: &mut EvalContext, t: f64) -> Option<DVec3> {
    match construction {
        Construction::Graph {
            variable,
            expression,
            ..
        } => {
            ctx.variables.push((variable.clone(), Value::Real(t)));
            let y = expression.evaluate(ctx);
            ctx.variables.pop();
            Some(DVec3::new(t, y?.as_real()?, 0.0))
        }
        Construction::Curve {
            variable, position, ..
        } => {
            ctx.variables.push((variable.clone(), Value::Real(t)));
            let p = position.evaluate(ctx);
            ctx.variables.pop();
            p?.as_vector()
        }
        Construction::Circle { .. }
        | Construction::Number { .. }
        | Construction::Point { .. }
        | Construction::PointOn { .. }
        | Construction::Segment { .. }
        | Construction::Camera { .. } => None,
    }
}

fn sample_pieces(
    construction: &Construction,
    from: f64,
    to: f64,
    camera: &Camera,
    canvas: &Canvas,
    ctx: &mut EvalContext,
    margin: f64,
) -> Vec<Vec<DVec2>> {
    let mut sampler = Sampler {
        construction,
        ctx,
        camera,
        canvas,
        margin,
        pieces: Vec::new(),
        current: Vec::new(),
    };
    let mut a = sampler.sample(from);
    sampler.emit(a.point);

    for i in 1..=GRID {
        let b = sampler.sample(grid_parameter(from, to, i));
        let m = sampler.sample((a.t + b.t) / 2.0);

        sampler.refine(a, m, b, 0);
        a = b;
    }
    sampler.emit(None);
    sampler.pieces
}

fn grid_parameter(from: f64, to: f64, i: u32) -> f64 {
    if i == 0 {
        from
    } else if i == GRID {
        to
    } else {
        let shift = (f64::from(i) * OFFSET).fract() / 2.0;
        from + (to - from) * (f64::from(i) - shift) / f64::from(GRID)
    }
}

fn distance_to_segment(p: DVec2, a: DVec2, b: DVec2) -> f64 {
    p.distance(a + (b - a) * segment_parameter(p, a, b))
}

pub(crate) fn segment_parameter(p: DVec2, a: DVec2, b: DVec2) -> f64 {
    let ab = b - a;
    if ab.length_squared() == 0.0 {
        return 0.0;
    }
    ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0)
}

fn is_jump(a: DVec2, q1: DVec2, m: DVec2, q3: DVec2, b: DVec2) -> bool {
    let half = a.distance(m).max(m.distance(b));
    let quarter = a
        .distance(q1)
        .max(q1.distance(m))
        .max(m.distance(q3))
        .max(q3.distance(b));
    half > 2.0 * TOLERANCE && quarter >= JUMP_RATIO * half
}

fn visible_area(canvas: &Canvas, margin: f64) -> Rect {
    Rect::new(
        -margin,
        -margin,
        f64::from(canvas.format.width()) + margin,
        f64::from(canvas.format.height()) + margin,
    )
}

pub(crate) fn clip_segment(p: DVec2, q: DVec2, area: Rect) -> Option<(f64, f64)> {
    let d = q - p;
    let mut enter: f64 = 0.0;
    let mut exit: f64 = 1.0;

    for (direction, room) in [
        (-d.x, p.x - area.x0),
        (d.x, area.x1 - p.x),
        (-d.y, p.y - area.y0),
        (d.y, area.y1 - p.y),
    ] {
        if direction == 0.0 {
            if room < 0.0 {
                return None;
            }
        } else if direction < 0.0 {
            enter = enter.max(room / direction)
        } else {
            exit = exit.min(room / direction)
        }
    }

    match enter < exit {
        true => Some((enter, exit)),
        false => None,
    }
}

fn clip_pieces(pieces: &[Vec<DVec2>], area: Rect) -> Vec<Vec<DVec2>> {
    let mut clipped: Vec<Vec<DVec2>> = Vec::new();

    for piece in pieces {
        let mut current: Vec<DVec2> = Vec::new();
        for pair in piece.windows(2) {
            let (p, q) = (pair[0], pair[1]);
            let Some((enter, exit)) = clip_segment(p, q, area) else {
                continue;
            };

            let start = p.lerp(q, enter);
            if current.last() != Some(&start) {
                if current.len() >= 2 {
                    clipped.push(current);
                }
                current = vec![start];
            }
            current.push(p.lerp(q, exit));
        }

        if current.len() >= 2 {
            clipped.push(current);
        }
    }

    clipped
}

#[cfg(test)]
mod tests;

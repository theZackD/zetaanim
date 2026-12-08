use crate::document::Document;
use crate::language::Language;
use crate::panels::viewport::{Placement, View};
use crate::theme::ViewportStyle;
use crate::tools::Tool;
use eframe::egui;
use zl_scene::{
    BinaryOp, BuiltInFn, Callee, Camera, Canvas, CommandError, Construction, Creation, DVec2,
    DVec3, EvaluatedScene, Expr, Object, ObjectId, ObjectStyle, ObjectValue, Origin, Property,
    Scene, Value,
};

const SNAP_DISTANCE: f64 = 8.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Endpoint {
    Existing(ObjectId),
    New(DVec3),
}

#[derive(Clone, Copy)]
enum Figure {
    Segment,
    Circle,
}

#[derive(Clone, Copy)]
struct Click {
    target: Option<Endpoint>,
    camera: Camera,
    pixel: DVec2,
    point_size: f64,
}

#[derive(Clone, Copy)]
struct Mark {
    pixel: DVec2,
    new: bool,
}

pub fn interact(
    ui: &egui::Ui,
    tool: Tool,
    document: &mut Document,
    view: &View,
    style: &ViewportStyle,
    language: Language,
) {
    let figure = match tool {
        Tool::Select => return,
        Tool::Point => None,
        Tool::Segment => Some(Figure::Segment),
        Tool::Circle => Some(Figure::Circle),
    };
    let placement = view.placement;
    let pointer = view
        .response
        .hover_pos()
        .and_then(|position| placement.pixel(position));
    let first = document.construction();
    if pointer.is_none() && first.is_none() {
        return;
    }
    let scene = document.history.scene();
    let evaluated = scene.evaluate(document.playback.time());
    let camera = scene.camera(&evaluated);
    let canvas = scene.canvas();
    let tolerance = SNAP_DISTANCE * placement.point_size();
    let start = first.and_then(|endpoint| {
        endpoint_mark(&evaluated, camera, &canvas, endpoint).map(|mark| (endpoint, mark))
    });
    let target = pointer.and_then(|pixel| find_target(scene, &evaluated, start, pixel, tolerance));
    let painter = ui.painter();
    if let Some(target) = target {
        show_target(painter, scene, &evaluated, camera, target, placement, style);
    }
    if let (Some(figure), Some((_, start))) = (figure, start) {
        let end = match target {
            Some(endpoint) => endpoint_mark(&evaluated, camera, &canvas, endpoint)
                .map(|mark| Mark { new: false, ..mark }),
            None => pointer.map(|pixel| Mark { pixel, new: true }),
        };
        show_preview(painter, figure, start, end, placement, style);
    }
    if let Some(pixel) = pointer
        && view.response.clicked()
    {
        let click = Click {
            target,
            camera,
            pixel,
            point_size: placement.point_size(),
        };
        if let Err(error) = create(tool, document, click) {
            report(&error, language);
        }
    }
}

fn find_target(
    scene: &Scene,
    evaluated: &EvaluatedScene,
    start: Option<(Endpoint, Mark)>,
    pixel: DVec2,
    tolerance: f64,
) -> Option<Endpoint> {
    if let Some((endpoint, mark)) = start
        && mark.new
        && (mark.pixel.distance(pixel) - ObjectStyle::default().point_radius).max(0.0) <= tolerance
    {
        return Some(endpoint);
    }
    scene
        .nearest_point(evaluated, pixel, tolerance)
        .map(Endpoint::Existing)
}

fn show_target(
    painter: &egui::Painter,
    scene: &Scene,
    evaluated: &EvaluatedScene,
    camera: Camera,
    target: Endpoint,
    placement: Placement,
    style: &ViewportStyle,
) {
    let (center, radius) = match target {
        Endpoint::Existing(id) => {
            let (Some(center), Some(object)) = (
                point_pixel(evaluated, camera, &scene.canvas(), id),
                scene.get(id),
            ) else {
                return;
            };
            (center, object.style.point_radius)
        }
        Endpoint::New(position) => {
            let Some(center) = camera.to_canvas(position, &scene.canvas()) else {
                return;
            };
            (center, ObjectStyle::default().point_radius)
        }
    };
    let radius = radius.max(0.0) / placement.point_size();
    painter.circle_stroke(
        placement.screen(center),
        radius as f32 + style.highlight_gap,
        style.highlight,
    );
}

fn show_preview(
    painter: &egui::Painter,
    figure: Figure,
    start: Mark,
    end: Option<Mark>,
    placement: Placement,
    style: &ViewportStyle,
) {
    let dot = (ObjectStyle::default().point_radius / placement.point_size()) as f32;
    let from = placement.screen(start.pixel);
    if let Some(end) = end {
        let to = placement.screen(end.pixel);
        match figure {
            Figure::Segment => {
                painter.line_segment([from, to], style.highlight);
            }
            Figure::Circle => {
                painter.circle_stroke(from, from.distance(to), style.highlight);
            }
        }
        if end.new {
            painter.circle_filled(to, dot, style.highlight.color);
        }
    }
    if start.new {
        painter.circle_filled(from, dot, style.highlight.color);
    }
}

fn point_pixel(
    evaluated: &EvaluatedScene,
    camera: Camera,
    canvas: &Canvas,
    id: ObjectId,
) -> Option<DVec2> {
    let Some(ObjectValue::Point(position)) = evaluated.values.get(&id) else {
        return None;
    };
    camera.to_canvas(*position, canvas)
}

fn endpoint_mark(
    evaluated: &EvaluatedScene,
    camera: Camera,
    canvas: &Canvas,
    endpoint: Endpoint,
) -> Option<Mark> {
    match endpoint {
        Endpoint::Existing(id) => Some(Mark {
            pixel: point_pixel(evaluated, camera, canvas, id)?,
            new: false,
        }),
        Endpoint::New(position) => Some(Mark {
            pixel: camera.to_canvas(position, canvas)?,
            new: true,
        }),
    }
}

fn create(tool: Tool, document: &mut Document, click: Click) -> Result<(), CommandError> {
    match tool {
        Tool::Select => Ok(()),
        Tool::Point => match click.target {
            Some(_) => Ok(()),
            None => place_point(document, click),
        },
        Tool::Segment => add_end(document, Figure::Segment, click),
        Tool::Circle => add_end(document, Figure::Circle, click),
    }
}

fn place_point(document: &mut Document, click: Click) -> Result<(), CommandError> {
    let Some(position) = position_at(&document.history.scene().canvas(), click) else {
        return Ok(());
    };
    let mut creation = document.history.scene().creation();
    let id = document.history.reserve_id()?;
    let name = creation.free_point_name();
    creation.add(id, free_point(name, position));
    document.execute(creation.finish())
}

fn add_end(document: &mut Document, figure: Figure, click: Click) -> Result<(), CommandError> {
    let end = match click.target {
        Some(endpoint) => endpoint,
        None => match position_at(&document.history.scene().canvas(), click) {
            Some(position) => Endpoint::New(position),
            None => return Ok(()),
        },
    };
    match document.construction() {
        None => {
            document.start_construction(end);
            Ok(())
        }
        Some(first) if first == end => Ok(()),
        Some(first) => {
            document.cancel_construction();
            build(document, figure, first, end)
        }
    }
}

fn build(
    document: &mut Document,
    figure: Figure,
    first: Endpoint,
    second: Endpoint,
) -> Result<(), CommandError> {
    let mut creation = document.history.scene().creation();
    let (start, start_name) = endpoint(document, &mut creation, first)?;
    let (end, end_name) = endpoint(document, &mut creation, second)?;
    let id = document.history.reserve_id()?;
    let (name, construction) = match figure {
        Figure::Segment => (
            creation.free_segment_name(&start_name, &end_name),
            Construction::Segment {
                start: position(start),
                end: position(end),
            },
        ),
        Figure::Circle => (
            creation.free_circle_name(),
            Construction::Circle {
                center: position(start),
                radius: distance(start, end),
            },
        ),
    };
    creation.add(
        id,
        Object {
            name,
            origin: Origin::Mouse,
            construction,
            style: ObjectStyle::default(),
        },
    );
    document.execute(creation.finish())
}

fn endpoint(
    document: &mut Document,
    creation: &mut Creation,
    endpoint: Endpoint,
) -> Result<(ObjectId, String), CommandError> {
    match endpoint {
        Endpoint::Existing(id) => {
            let object = document
                .history
                .scene()
                .get(id)
                .ok_or(CommandError::UnknownObject(id))?;
            Ok((id, object.name.clone()))
        }
        Endpoint::New(position) => {
            let id = document.history.reserve_id()?;
            let name = creation.free_point_name();
            creation.add(id, free_point(name.clone(), position));
            Ok((id, name))
        }
    }
}

fn free_point(name: String, position: DVec3) -> Object {
    Object {
        name,
        origin: Origin::Mouse,
        construction: Construction::Point {
            position: Expr::Constant(Value::Vector(position)),
        },
        style: ObjectStyle::default(),
    }
}

fn position(id: ObjectId) -> Expr {
    Expr::Reference {
        object: id,
        property: Property::Position,
    }
}

fn distance(center: ObjectId, through: ObjectId) -> Expr {
    Expr::Call {
        callee: Callee::BuiltIn(BuiltInFn::Norm),
        args: vec![Expr::Binary {
            op: BinaryOp::Sub,
            left: Box::new(position(through)),
            right: Box::new(position(center)),
        }],
    }
}

fn position_at(canvas: &Canvas, click: Click) -> Option<DVec3> {
    let position = click.camera.to_scene(click.pixel, canvas)?;
    let resolution = click.point_size / click.camera.scale()?;
    Some(DVec3::new(
        round_to(position.x, resolution),
        round_to(position.y, resolution),
        0.0,
    ))
}

fn round_to(value: f64, resolution: f64) -> f64 {
    let decimals = -resolution.log10().floor();
    if !decimals.is_finite() {
        return value;
    }
    let decimals = decimals as i32;
    let rounded = if decimals >= 0 {
        let scale = 10f64.powi(decimals);
        (value * scale).round() / scale
    } else {
        let step = 10f64.powi(-decimals);
        (value / step).round() * step
    };
    if !rounded.is_finite() {
        value
    } else if rounded == 0.0 {
        0.0
    } else {
        rounded
    }
}

fn report(error: &CommandError, language: Language) {
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title(language.cannot_create())
        .set_description(format!("{}\n\n{error:?}", language.creation_failure(error)))
        .set_buttons(rfd::MessageButtons::Ok)
        .show();
}

#[cfg(test)]
mod tests;

use crate::alert;
use crate::document::Document;
use crate::language::Language;
use crate::overlay::{self, Outline, SNAP_DISTANCE};
use crate::panels::viewport::{Placement, View};
use crate::rounding::{round_parameter, round_to};
use crate::theme::ViewportStyle;
use crate::tools::Tool;
use eframe::egui;
use zl_scene::{
    BinaryOp, BuiltInFn, Callee, Camera, Canvas, CommandError, Construction, Creation, DVec2,
    DVec3, EvaluatedScene, Expr, Object, ObjectId, ObjectStyle, ObjectValue, Origin, Property,
    Scene, Value,
};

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

#[derive(Clone, Copy, PartialEq, Debug)]
struct LineClick {
    object: ObjectId,
    parameter: f64,
}

pub fn interact(
    ui: &egui::Ui,
    tool: Tool,
    document: &mut Document,
    view: &View,
    style: &ViewportStyle,
    language: Language,
) {
    let result = match tool {
        Tool::Select => Ok(()),
        Tool::Point => hover(ui, None, document, view, style)
            .map_or(Ok(()), |click| create(tool, document, click)),
        Tool::Segment => hover(ui, Some(Figure::Segment), document, view, style)
            .map_or(Ok(()), |click| create(tool, document, click)),
        Tool::Circle => hover(ui, Some(Figure::Circle), document, view, style)
            .map_or(Ok(()), |click| create(tool, document, click)),
        Tool::PointOn => hover_line(ui, document, view, style)
            .map_or(Ok(()), |click| place_on_line(document, click)),
    };
    if let Err(error) = result {
        alert::command_failure(language.cannot_create(), &error, language);
    }
}

fn hover_line(
    ui: &egui::Ui,
    document: &Document,
    view: &View,
    style: &ViewportStyle,
) -> Option<LineClick> {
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
    let (object, parameter) = scene.nearest_line(evaluated, pixel, tolerance)?;
    let outline = Outline::of(scene, evaluated, camera, object)?;
    let parameter = round_parameter(scene, evaluated, object, parameter, placement.point_size());
    let spot = camera.to_canvas(
        scene.point_on(evaluated, object, parameter)?,
        &scene.canvas(),
    )?;
    let painter = ui.painter();
    overlay::hover(painter, outline, placement, style);
    let dot = (ObjectStyle::default().point_radius / placement.point_size()) as f32;
    painter.circle_filled(placement.screen(spot), dot, style.highlight.color);
    view.response
        .clicked()
        .then_some(LineClick { object, parameter })
}

fn hover(
    ui: &egui::Ui,
    figure: Option<Figure>,
    document: &Document,
    view: &View,
    style: &ViewportStyle,
) -> Option<Click> {
    let placement = view.placement;
    let pointer = view
        .response
        .hover_pos()
        .and_then(|position| placement.pixel(position));
    let first = document.construction();
    if pointer.is_none() && first.is_none() {
        return None;
    }
    let scene = document.history.scene();
    let evaluated = document
        .viewport
        .evaluation(document.playback.time(), document.history.revision())?;
    let camera = scene.camera(evaluated);
    let canvas = scene.canvas();
    let tolerance = SNAP_DISTANCE * placement.point_size();
    let start = first.and_then(|endpoint| {
        endpoint_mark(evaluated, camera, &canvas, endpoint).map(|mark| (endpoint, mark))
    });
    let target = pointer.and_then(|pixel| find_target(scene, evaluated, start, pixel, tolerance));
    let painter = ui.painter();
    if let Some(target) = target {
        show_target(painter, scene, evaluated, camera, target, placement, style);
    }
    if let (Some(figure), Some((_, start))) = (figure, start) {
        let end = match target {
            Some(endpoint) => endpoint_mark(evaluated, camera, &canvas, endpoint)
                .map(|mark| Mark { new: false, ..mark }),
            None => pointer.map(|pixel| Mark { pixel, new: true }),
        };
        show_preview(painter, figure, start, end, placement, style);
    }
    let pixel = pointer?;
    view.response.clicked().then_some(Click {
        target,
        camera,
        pixel,
        point_size: placement.point_size(),
    })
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
    let outline = match target {
        Endpoint::Existing(id) => Outline::of(scene, evaluated, camera, id),
        Endpoint::New(position) => {
            camera
                .to_canvas(position, &scene.canvas())
                .map(|center| Outline::Point {
                    center,
                    radius: ObjectStyle::default().point_radius,
                })
        }
    };
    if let Some(outline) = outline {
        overlay::hover(painter, outline, placement, style);
    }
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
        Tool::PointOn => Ok(()),
    }
}

fn place_on_line(document: &mut Document, click: LineClick) -> Result<(), CommandError> {
    let mut creation = document.history.scene().creation();
    let id = document.history.reserve_id()?;
    let name = creation.free_point_name();
    creation.add(
        id,
        Object {
            name,
            origin: Origin::Mouse,
            construction: Construction::PointOn {
                object: click.object,
                parameter: Expr::Constant(Value::Real(click.parameter)),
            },
            style: ObjectStyle::default(),
        },
    );
    document.execute(creation.finish())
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

#[cfg(test)]
mod tests;

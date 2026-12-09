use crate::alert;
use crate::document::Document;
use crate::language::Language;
use crate::panels::viewport::Placement;
use crate::rounding::round_to;
use std::collections::BTreeSet;
use std::f64::consts::TAU;
use zl_scene::{
    Command, Construction, DVec2, DVec3, EvaluatedScene, Expr, Object, ObjectId, ObjectValue,
    Property, Scene, Value,
};

#[derive(Clone, PartialEq, Debug)]
pub struct Drag {
    point: ObjectId,
    origin: DVec2,
    revision: u64,
    kind: Kind,
}

#[derive(Clone, PartialEq, Debug)]
enum Kind {
    Free { start: DVec3 },
    Along,
    Number { number: ObjectId },
    Many { points: Vec<(ObjectId, DVec3)> },
}

pub fn can_move(scene: &Scene, selection: &BTreeSet<ObjectId>, grabbed: ObjectId) -> bool {
    plan(scene, selection, grabbed).is_some()
}

pub fn start(document: &mut Document, grabbed: ObjectId, origin: DVec2) -> bool {
    let Some(kind) = plan(document.history.scene(), document.selection(), grabbed) else {
        return false;
    };
    let revision = document.history.revision();
    document.start_drag(Drag {
        point: grabbed,
        origin,
        revision,
        kind,
    });
    true
}

pub fn update(document: &mut Document, placement: Placement, pointer: DVec2, language: Language) {
    let Some(drag) = document.drag().cloned() else {
        return;
    };
    let command = document
        .viewport
        .evaluation(document.playback.time(), document.history.revision())
        .and_then(|evaluated| {
            command(
                document.history.scene(),
                evaluated,
                drag,
                pointer,
                placement.point_size(),
            )
        });
    if let Some(command) = command
        && let Err(error) = document.execute_merging(command)
    {
        document.take_drag();
        alert::command_failure(language.cannot_move(), &error, language);
    }
}

pub fn cancel(document: &mut Document) -> bool {
    let Some(drag) = document.take_drag() else {
        return false;
    };
    if document.history.revision() != drag.revision {
        document.undo();
    }
    true
}

fn plan(scene: &Scene, selection: &BTreeSet<ObjectId>, grabbed: ObjectId) -> Option<Kind> {
    let roots: Vec<ObjectId> = if selection.contains(&grabbed) && selection.len() > 1 {
        selection.iter().copied().collect()
    } else {
        vec![grabbed]
    };
    if let [single] = roots.as_slice()
        && is_point(&scene.get(*single)?.construction)
    {
        return movement(scene, *single);
    }
    let mut points = Vec::new();
    for id in scene.free_points_of(&roots) {
        if let Some(start) = scene.get(id)?.construction.free_position() {
            points.push((id, start));
        }
    }
    (!points.is_empty()).then_some(Kind::Many { points })
}

fn is_point(construction: &Construction) -> bool {
    match construction {
        Construction::Point { .. } | Construction::PointOn { .. } => true,
        Construction::Number { .. }
        | Construction::Segment { .. }
        | Construction::Circle { .. }
        | Construction::Graph { .. }
        | Construction::Curve { .. }
        | Construction::Camera { .. } => false,
    }
}

fn movement(scene: &Scene, id: ObjectId) -> Option<Kind> {
    let construction = &scene.get(id)?.construction;
    if let Some(start) = construction.free_position() {
        return Some(Kind::Free { start });
    }
    match construction {
        Construction::PointOn {
            parameter: Expr::Constant(Value::Real(_)),
            ..
        } => Some(Kind::Along),
        Construction::PointOn {
            parameter:
                Expr::Reference {
                    object: number,
                    property: Property::Value,
                },
            ..
        } => match &scene.get(*number)?.construction {
            Construction::Number {
                value: Expr::Constant(Value::Real(_)),
            } => Some(Kind::Number { number: *number }),
            Construction::Number { .. }
            | Construction::Point { .. }
            | Construction::PointOn { .. }
            | Construction::Segment { .. }
            | Construction::Circle { .. }
            | Construction::Graph { .. }
            | Construction::Curve { .. }
            | Construction::Camera { .. } => None,
        },
        Construction::Point { .. }
        | Construction::PointOn { .. }
        | Construction::Number { .. }
        | Construction::Segment { .. }
        | Construction::Circle { .. }
        | Construction::Graph { .. }
        | Construction::Curve { .. }
        | Construction::Camera { .. } => None,
    }
}

fn command(
    scene: &Scene,
    evaluated: &EvaluatedScene,
    drag: Drag,
    pointer: DVec2,
    point_size: f64,
) -> Option<Command> {
    match &drag.kind {
        Kind::Free { start } => {
            let offset = rounded_offset(scene, evaluated, drag.origin, pointer, point_size)?;
            replace(scene, drag.point, free_point(*start + offset))
        }
        Kind::Many { points } => {
            let offset = rounded_offset(scene, evaluated, drag.origin, pointer, point_size)?;
            let mut changed = false;
            let mut commands = Vec::new();
            for (id, start) in points {
                let object = scene.get(*id)?;
                let construction = free_point(*start + offset);
                changed |= object.construction != construction;
                commands.push(Command::ReplaceObject {
                    id: *id,
                    object: Box::new(Object {
                        construction,
                        ..object.clone()
                    }),
                });
            }
            changed.then_some(Command::Group(commands))
        }
        Kind::Along => {
            let Construction::PointOn {
                object,
                parameter: Expr::Constant(Value::Real(previous)),
            } = scene.get(drag.point)?.construction
            else {
                return None;
            };
            let parameter = slide(scene, evaluated, object, previous, pointer, point_size)?;
            replace(
                scene,
                drag.point,
                Construction::PointOn {
                    object,
                    parameter: Expr::Constant(Value::Real(parameter)),
                },
            )
        }
        Kind::Number { number } => {
            let number = *number;
            let Construction::PointOn { object, .. } = scene.get(drag.point)?.construction else {
                return None;
            };
            let Construction::Number {
                value: Expr::Constant(Value::Real(previous)),
            } = scene.get(number)?.construction
            else {
                return None;
            };
            let value = slide(scene, evaluated, object, previous, pointer, point_size)?;
            replace(
                scene,
                number,
                Construction::Number {
                    value: Expr::Constant(Value::Real(value)),
                },
            )
        }
    }
}

fn rounded_offset(
    scene: &Scene,
    evaluated: &EvaluatedScene,
    origin: DVec2,
    pointer: DVec2,
    point_size: f64,
) -> Option<DVec3> {
    let camera = scene.camera(evaluated);
    let canvas = scene.canvas();
    let offset = camera.to_scene(pointer, &canvas)? - camera.to_scene(origin, &canvas)?;
    let resolution = point_size / camera.scale()?;
    Some(DVec3::new(
        round_to(offset.x, resolution),
        round_to(offset.y, resolution),
        0.0,
    ))
}

fn free_point(position: DVec3) -> Construction {
    Construction::Point {
        position: Expr::Constant(Value::Vector(position)),
    }
}

fn slide(
    scene: &Scene,
    evaluated: &EvaluatedScene,
    object: ObjectId,
    previous: f64,
    pointer: DVec2,
    point_size: f64,
) -> Option<f64> {
    let projected = scene.project_on(evaluated, object, pointer)?;
    let camera = scene.camera(evaluated);
    let canvas = scene.canvas();
    let (parameter, scale) = match evaluated.values.get(&object)? {
        ObjectValue::Segment { start, end } => {
            let a = camera.to_canvas(*start, &canvas)?;
            let b = camera.to_canvas(*end, &canvas)?;
            (projected, a.distance(b))
        }
        ObjectValue::Circle { radius, .. } => {
            let turns = ((previous - projected) / TAU).round();
            (projected + TAU * turns, radius * camera.scale()?)
        }
        ObjectValue::Number(_)
        | ObjectValue::Point(_)
        | ObjectValue::Curve { .. }
        | ObjectValue::Camera { .. } => return None,
    };
    Some(round_to(parameter, point_size / scale))
}

fn replace(scene: &Scene, id: ObjectId, construction: Construction) -> Option<Command> {
    let object = scene.get(id)?;
    if object.construction == construction {
        return None;
    }
    Some(Command::ReplaceObject {
        id,
        object: Box::new(Object {
            construction,
            ..object.clone()
        }),
    })
}

#[cfg(test)]
mod tests;

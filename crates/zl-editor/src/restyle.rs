use std::collections::BTreeSet;
use zl_scene::{Color, Command, Construction, LineStyle, Object, ObjectId, ObjectStyle, Scene};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    Point,
    Line,
    Hidden,
}

pub fn shape(construction: &Construction) -> Shape {
    match construction {
        Construction::Point { .. } | Construction::PointOn { .. } => Shape::Point,
        Construction::Segment { .. }
        | Construction::Circle { .. }
        | Construction::Graph { .. }
        | Construction::Curve { .. } => Shape::Line,
        Construction::Number { .. } | Construction::Camera { .. } => Shape::Hidden,
    }
}

pub fn draws(scene: &Scene, ids: &BTreeSet<ObjectId>) -> bool {
    ids.iter()
        .filter_map(|id| scene.get(*id))
        .any(|object| shape(&object.construction) != Shape::Hidden)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shared<T> {
    Absent,
    Same(T),
    Mixed { first: T },
}

impl<T: Copy + PartialEq> Shared<T> {
    fn of(values: &[T]) -> Shared<T> {
        match values {
            [] => Shared::Absent,
            [first, rest @ ..] => {
                if rest.iter().all(|value| value == first) {
                    Shared::Same(*first)
                } else {
                    Shared::Mixed { first: *first }
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Summary {
    pub color: Shared<Option<Color>>,
    pub width: Shared<f64>,
    pub line: Shared<LineStyle>,
    pub point_radius: Shared<f64>,
}

pub fn summary(scene: &Scene, ids: &BTreeSet<ObjectId>) -> Summary {
    let mut colors = Vec::new();
    let mut widths = Vec::new();
    let mut lines = Vec::new();
    let mut radii = Vec::new();
    for object in ids.iter().filter_map(|id| scene.get(*id)) {
        let style = object.style;
        match shape(&object.construction) {
            Shape::Point => {
                colors.push(style.color);
                radii.push(style.point_radius);
            }
            Shape::Line => {
                colors.push(style.color);
                widths.push(style.width);
                lines.push(style.line);
            }
            Shape::Hidden => {}
        }
    }
    Summary {
        color: Shared::of(&colors),
        width: Shared::of(&widths),
        line: Shared::of(&lines),
        point_radius: Shared::of(&radii),
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Change {
    Color(Option<Color>),
    Width(f64),
    Line(LineStyle),
    PointRadius(f64),
}

impl Change {
    fn applies_to(self, shape: Shape) -> bool {
        match self {
            Change::Color(_) => shape != Shape::Hidden,
            Change::Width(_) | Change::Line(_) => shape == Shape::Line,
            Change::PointRadius(_) => shape == Shape::Point,
        }
    }

    fn apply(self, style: ObjectStyle) -> ObjectStyle {
        match self {
            Change::Color(color) => ObjectStyle { color, ..style },
            Change::Width(width) => ObjectStyle { width, ..style },
            Change::Line(line) => ObjectStyle { line, ..style },
            Change::PointRadius(point_radius) => ObjectStyle {
                point_radius,
                ..style
            },
        }
    }
}

pub fn command(scene: &Scene, ids: &BTreeSet<ObjectId>, change: Change) -> Option<Command> {
    let mut changed = false;
    let mut commands = Vec::new();
    for id in ids {
        let Some(object) = scene.get(*id) else {
            continue;
        };
        if !change.applies_to(shape(&object.construction)) {
            continue;
        }
        let style = change.apply(object.style);
        changed |= style != object.style;
        commands.push(Command::ReplaceObject {
            id: *id,
            object: Box::new(Object {
                style,
                ..object.clone()
            }),
        });
    }
    changed.then_some(Command::Group(commands))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Swatch {
    Blue,
    Orange,
    Green,
    Purple,
    Red,
    Yellow,
    Black,
    Gray,
}

impl Swatch {
    pub const ALL: [Swatch; 8] = [
        Swatch::Blue,
        Swatch::Orange,
        Swatch::Green,
        Swatch::Purple,
        Swatch::Red,
        Swatch::Yellow,
        Swatch::Black,
        Swatch::Gray,
    ];

    pub fn color(self) -> Color {
        let (r, g, b) = match self {
            Swatch::Blue => (0x28, 0x5A, 0xC8),
            Swatch::Orange => (0xDC, 0x6E, 0x1E),
            Swatch::Green => (0x28, 0x96, 0x50),
            Swatch::Purple => (0x8C, 0x3C, 0xAA),
            Swatch::Red => (0xD3, 0x28, 0x1F),
            Swatch::Yellow => (0xE8, 0xB0, 0x04),
            Swatch::Black => (0x1E, 0x1E, 0x1E),
            Swatch::Gray => (0xAA, 0xAA, 0xAA),
        };
        Color { r, g, b, a: 255 }
    }
}

#[cfg(test)]
mod tests;

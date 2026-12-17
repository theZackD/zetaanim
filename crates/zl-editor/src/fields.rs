use zl_scene::{Construction, Expr};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Value,
    Position,
    Start,
    End,
    Center,
    Radius,
    Parameter,
    Extent,
    Function,
    From,
    To,
}

pub fn fields(construction: &Construction) -> Vec<(Field, &Expr)> {
    match construction {
        Construction::Point { position } => vec![(Field::Position, position)],
        Construction::PointOn { parameter, .. } => vec![(Field::Parameter, parameter)],
        Construction::Number { value } => vec![(Field::Value, value)],
        Construction::Segment { start, end } => vec![(Field::Start, start), (Field::End, end)],
        Construction::Circle { center, radius } => {
            vec![(Field::Center, center), (Field::Radius, radius)]
        }
        Construction::Graph {
            expression,
            from,
            to,
            ..
        } => vec![
            (Field::Function, expression),
            (Field::From, from),
            (Field::To, to),
        ],
        Construction::Curve {
            position, from, to, ..
        } => vec![
            (Field::Position, position),
            (Field::From, from),
            (Field::To, to),
        ],
        Construction::Camera { center, extent } => {
            vec![(Field::Center, center), (Field::Extent, extent)]
        }
    }
}

pub fn bound_variable(construction: &Construction) -> Option<&str> {
    match construction {
        Construction::Graph { variable, .. } | Construction::Curve { variable, .. } => {
            Some(variable)
        }
        Construction::Point { .. }
        | Construction::PointOn { .. }
        | Construction::Number { .. }
        | Construction::Segment { .. }
        | Construction::Circle { .. }
        | Construction::Camera { .. } => None,
    }
}

#[cfg(test)]
mod tests;

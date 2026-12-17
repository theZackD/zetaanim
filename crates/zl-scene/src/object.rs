use std::collections::BTreeSet;

use glam::DVec3;

use crate::{EvalContext, Expr, ObjectId, ObjectStyle, Property, Value};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Origin {
    Mouse,
    Script,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Construction {
    Point {
        position: Expr,
    },
    PointOn {
        object: ObjectId,
        parameter: Expr,
    },
    Number {
        value: Expr,
    },
    Segment {
        start: Expr,
        end: Expr,
    },
    Circle {
        center: Expr,
        radius: Expr,
    },
    Graph {
        variable: String,
        expression: Expr,
        from: Expr,
        to: Expr,
    },
    Curve {
        variable: String,
        position: Expr,
        from: Expr,
        to: Expr,
    },
    Camera {
        center: Expr,
        extent: Expr,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum ObjectValue {
    Number(Value),
    Point(DVec3),
    Segment { start: DVec3, end: DVec3 },
    Circle { center: DVec3, radius: f64 },
    Curve(CurveShape),
    Camera { center: DVec3, extent: f64 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct CurveShape {
    pub from: f64,
    pub to: f64,
    pub variable: String,
    pub position: Expr,
}

impl CurveShape {
    pub fn point(&self, ctx: &mut EvalContext, t: f64) -> Option<DVec3> {
        ctx.variables.push((self.variable.clone(), Value::Real(t)));
        let position = self.position.evaluate(ctx);
        ctx.variables.pop();
        position?.as_vector()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Object {
    pub name: String,
    pub origin: Origin,
    pub construction: Construction,
    pub style: ObjectStyle,
}

impl Construction {
    pub fn free_position(&self) -> Option<DVec3> {
        match self {
            Construction::Point {
                position: Expr::Constant(Value::Vector(position)),
            } => Some(*position),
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

    pub fn evaluate(&self, ctx: &mut EvalContext) -> Option<ObjectValue> {
        match self {
            Construction::Point { position } => {
                Some(ObjectValue::Point(position.evaluate(ctx)?.as_vector()?))
            }

            Construction::PointOn { object, parameter } => {
                let t = parameter.evaluate(ctx)?.as_real()?;
                let position = match ctx.objects.get(object)? {
                    ObjectValue::Segment { start, end } => Value::Vector(*start)
                        .interpolate(&Value::Vector(*end), t.clamp(0.0, 1.0))?,
                    ObjectValue::Circle { center, radius } => {
                        Value::Vector(*center + *radius * DVec3::new(t.cos(), t.sin(), 0.0))
                            .finite()?
                    }
                    ObjectValue::Curve(curve) => {
                        let curve = curve.clone();
                        Value::Vector(curve.point(ctx, t.max(curve.from).min(curve.to))?)
                    }
                    ObjectValue::Number(_) | ObjectValue::Point(_) | ObjectValue::Camera { .. } => {
                        return None;
                    }
                };
                Some(ObjectValue::Point(position.as_vector()?))
            }

            Construction::Number { value } => {
                let val = value.evaluate(ctx)?;
                match val {
                    Value::Complex(_) | Value::Real(_) => Some(ObjectValue::Number(val)),
                    Value::Vector(_) => None,
                }
            }

            Construction::Segment { start, end } => {
                let s = start.evaluate(ctx)?.as_vector()?;
                let e = end.evaluate(ctx)?.as_vector()?;
                Some(ObjectValue::Segment { start: s, end: e })
            }

            Construction::Circle { center, radius } => {
                let c = center.evaluate(ctx)?.as_vector()?;
                let r = radius.evaluate(ctx)?.as_real()?;

                if r >= 0.0 {
                    Some(ObjectValue::Circle {
                        center: c,
                        radius: r,
                    })
                } else {
                    None
                }
            }

            Construction::Graph {
                variable,
                expression,
                from,
                to,
            } => {
                let position = Expr::Vector {
                    x: Box::new(Expr::Variable(variable.clone())),
                    y: Box::new(expression.clone()),
                    z: Box::new(Expr::Constant(Value::Real(0.0))),
                };
                curve_shape(variable, position, from, to, ctx)
            }
            Construction::Curve {
                variable,
                position,
                from,
                to,
            } => curve_shape(variable, position.clone(), from, to, ctx),
            Construction::Camera { center, extent } => {
                let center = center.evaluate(ctx)?.as_vector()?;
                let extent = extent.evaluate(ctx)?.as_real()?;
                if extent > 0.0 && extent.is_finite() {
                    Some(ObjectValue::Camera { center, extent })
                } else {
                    None
                }
            }
        }
    }

    pub fn dependencies(&self) -> BTreeSet<ObjectId> {
        match self {
            Construction::Point { position } => position.dependencies(),
            Construction::PointOn { object, parameter } => {
                let mut dependencies = parameter.dependencies();
                dependencies.insert(*object);
                dependencies
            }
            Construction::Number { value } => value.dependencies(),
            Construction::Circle { center, radius } => {
                let mut c = center.dependencies();
                c.extend(radius.dependencies());
                c
            }
            Construction::Segment { start, end } => {
                let mut s = start.dependencies();
                s.extend(end.dependencies());
                s
            }
            Construction::Graph {
                expression,
                from,
                to,
                ..
            } => {
                let mut g = expression.dependencies();
                g.extend(from.dependencies());
                g.extend(to.dependencies());
                g
            }
            Construction::Curve {
                position, from, to, ..
            } => {
                let mut c = position.dependencies();
                c.extend(from.dependencies());
                c.extend(to.dependencies());
                c
            }
            Construction::Camera { center, extent } => {
                let mut c = center.dependencies();
                c.extend(extent.dependencies());
                c
            }
        }
    }

    pub(crate) fn property_mut(&mut self, property: Property) -> Option<&mut Expr> {
        match self {
            Construction::Number { value } => match property {
                Property::Value => Some(value),
                Property::Position
                | Property::Start
                | Property::End
                | Property::Center
                | Property::Radius
                | Property::Extent
                | Property::Parameter => None,
            },
            Construction::PointOn { parameter, .. } => match property {
                Property::Parameter => Some(parameter),
                Property::Value
                | Property::Position
                | Property::Start
                | Property::End
                | Property::Center
                | Property::Radius
                | Property::Extent => None,
            },
            Construction::Point { position } => match property {
                Property::Position => Some(position),
                Property::Value
                | Property::Start
                | Property::End
                | Property::Center
                | Property::Radius
                | Property::Extent
                | Property::Parameter => None,
            },
            Construction::Segment { start, end } => match property {
                Property::Start => Some(start),
                Property::End => Some(end),
                Property::Value
                | Property::Position
                | Property::Center
                | Property::Radius
                | Property::Extent
                | Property::Parameter => None,
            },
            Construction::Circle { center, radius } => match property {
                Property::Center => Some(center),
                Property::Radius => Some(radius),
                Property::Value
                | Property::Position
                | Property::Start
                | Property::End
                | Property::Extent
                | Property::Parameter => None,
            },
            Construction::Camera { center, extent } => match property {
                Property::Center => Some(center),
                Property::Extent => Some(extent),
                Property::Value
                | Property::Position
                | Property::Start
                | Property::End
                | Property::Radius
                | Property::Parameter => None,
            },
            Construction::Graph { .. } | Construction::Curve { .. } => None,
        }
    }

    pub(crate) fn depth(&self) -> usize {
        match self {
            Construction::Number { value } => value.depth(),
            Construction::Point { position } => position.depth(),
            Construction::PointOn { parameter, .. } => parameter.depth(),
            Construction::Circle { center, radius } => center.depth().max(radius.depth()),
            Construction::Curve {
                position, from, to, ..
            } => position.depth().max(from.depth()).max(to.depth()),
            Construction::Graph {
                expression,
                from,
                to,
                ..
            } => expression.depth().max(from.depth().max(to.depth())),
            Construction::Segment { start, end } => start.depth().max(end.depth()),
            Construction::Camera { center, extent } => center.depth().max(extent.depth()),
        }
    }
}

impl ObjectValue {
    pub fn property(&self, property: Property) -> Option<Value> {
        match self {
            ObjectValue::Number(n) => match property {
                Property::Value => Some(n.clone()),
                Property::Position
                | Property::Start
                | Property::End
                | Property::Center
                | Property::Radius
                | Property::Extent
                | Property::Parameter => None,
            },
            ObjectValue::Point(v) => match property {
                Property::Position => Some(Value::Vector(*v)),
                Property::Value
                | Property::Start
                | Property::End
                | Property::Center
                | Property::Radius
                | Property::Extent
                | Property::Parameter => None,
            },
            ObjectValue::Circle { center, radius } => match property {
                Property::Center => Some(Value::Vector(*center)),
                Property::Radius => Some(Value::Real(*radius)),
                Property::Value
                | Property::Position
                | Property::Start
                | Property::End
                | Property::Extent
                | Property::Parameter => None,
            },
            ObjectValue::Segment { start, end } => match property {
                Property::Start => Some(Value::Vector(*start)),
                Property::End => Some(Value::Vector(*end)),
                Property::Value
                | Property::Position
                | Property::Center
                | Property::Radius
                | Property::Extent
                | Property::Parameter => None,
            },
            ObjectValue::Camera { center, extent } => match property {
                Property::Center => Some(Value::Vector(*center)),
                Property::Extent => Some(Value::Real(*extent)),
                Property::Value
                | Property::Position
                | Property::Start
                | Property::End
                | Property::Radius
                | Property::Parameter => None,
            },
            ObjectValue::Curve(_) => None,
        }
    }
}

fn curve_shape(
    variable: &str,
    position: Expr,
    from: &Expr,
    to: &Expr,
    ctx: &EvalContext,
) -> Option<ObjectValue> {
    if position
        .dependencies()
        .iter()
        .any(|dependency| !ctx.objects.contains_key(dependency))
    {
        return None;
    }
    let from = from.evaluate(ctx)?.as_real()?;
    let to = to.evaluate(ctx)?.as_real()?;
    (from < to).then(|| {
        ObjectValue::Curve(CurveShape {
            from,
            to,
            variable: variable.to_string(),
            position,
        })
    })
}

#[cfg(test)]
mod tests;

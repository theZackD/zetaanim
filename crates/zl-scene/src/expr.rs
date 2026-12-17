use num_complex::Complex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::f64::consts;

use crate::{ObjectId, Value};

pub const TIME_NAME: &str = "time";

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum UnaryOp {
    Neg,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum BuiltInFn {
    Sin,
    Cos,
    Tan,
    Sqrt,
    Exp,
    Ln,
    Abs,
    Asin,
    Acos,
    Atan,
    Atan2,
    Sinh,
    Cosh,
    Tanh,
    Log10,
    Log,
    Cbrt,
    NthRoot,
    Re,
    Im,
    Arg,
    Conj,
    ToComplex,
    ToPoint,
    X,
    Y,
    Dot,
    Cross,
    Norm,
    Floor,
    Ceil,
    Round,
    Sign,
    Min,
    Max,
    Chop,
    Factorial,
    Mod,
    Binomial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum MathConstant {
    Pi,
    E,
    I,
}

impl MathConstant {
    pub const ALL: [MathConstant; 3] = [MathConstant::Pi, MathConstant::E, MathConstant::I];

    pub fn name(self) -> &'static str {
        match self {
            MathConstant::Pi => "pi",
            MathConstant::E => "e",
            MathConstant::I => "i",
        }
    }

    pub fn value(self) -> Value {
        match self {
            MathConstant::Pi => Value::Real(consts::PI),
            MathConstant::E => Value::Real(consts::E),
            MathConstant::I => Value::Complex(Complex::new(0.0, 1.0)),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Property {
    Value,
    Position,
    Start,
    End,
    Center,
    Radius,
    Extent,
    Parameter,
}

impl Property {
    pub const ALL: [Property; 8] = [
        Property::Value,
        Property::Position,
        Property::Start,
        Property::End,
        Property::Center,
        Property::Radius,
        Property::Extent,
        Property::Parameter,
    ];

    pub fn function_name(self) -> Option<&'static str> {
        match self {
            Property::Value | Property::Position => None,
            Property::Start => Some("start"),
            Property::End => Some("end"),
            Property::Center => Some("center"),
            Property::Radius => Some("radius"),
            Property::Extent => Some("extent"),
            Property::Parameter => Some("parameter"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Callee {
    BuiltIn(BuiltInFn),
    User(ObjectId),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Expr {
    Constant(Value),
    MathConstant(MathConstant),
    Reference {
        object: ObjectId,
        property: Property,
    },
    Variable(String),
    Unary {
        op: UnaryOp,
        arg: Box<Expr>,
    },
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Call {
        callee: Callee,
        args: Vec<Expr>,
    },
    Vector {
        x: Box<Expr>,
        y: Box<Expr>,
        z: Box<Expr>,
    },
    Time,
}

impl Expr {
    pub fn dependencies(&self) -> BTreeSet<ObjectId> {
        let mut dependencies: BTreeSet<ObjectId> = BTreeSet::new();
        self.collect_dependencies(&mut dependencies);
        dependencies
    }

    fn collect_dependencies(&self, dependencies: &mut BTreeSet<ObjectId>) {
        match self {
            Expr::Constant(_) | Expr::MathConstant(_) | Expr::Variable(_) | Expr::Time => {}

            Expr::Reference { object, .. } => {
                dependencies.insert(*object);
            }
            Expr::Unary { arg, .. } => {
                arg.collect_dependencies(dependencies);
            }
            Expr::Binary { left, right, .. } => {
                left.collect_dependencies(dependencies);
                right.collect_dependencies(dependencies);
            }
            Expr::Call { callee, args } => {
                match callee {
                    Callee::User(id) => {
                        dependencies.insert(*id);
                    }
                    Callee::BuiltIn(_) => {}
                }
                for arg in args {
                    arg.collect_dependencies(dependencies);
                }
            }
            Expr::Vector { x, y, z } => {
                x.collect_dependencies(dependencies);
                y.collect_dependencies(dependencies);
                z.collect_dependencies(dependencies);
            }
        }
    }

    pub fn depth(&self) -> usize {
        match self {
            Expr::Constant(_)
            | Expr::MathConstant(_)
            | Expr::Variable(_)
            | Expr::Time
            | Expr::Reference { .. } => 1,
            Expr::Unary { arg, .. } => arg.depth() + 1,
            Expr::Binary { left, right, .. } => 1 + left.depth().max(right.depth()),
            Expr::Call { args, .. } => {
                let mut dep: usize = 0;
                for arg in args {
                    dep = dep.max(arg.depth());
                }
                dep + 1
            }
            Expr::Vector { x, y, z } => x.depth().max(y.depth().max(z.depth())) + 1,
        }
    }
}

#[cfg(test)]
mod tests;

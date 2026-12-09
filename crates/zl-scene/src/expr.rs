use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

use crate::{ObjectId, Value};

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
            Expr::Constant(_) | Expr::Variable(_) | Expr::Time => {}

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
            Expr::Constant(_) | Expr::Variable(_) | Expr::Time | Expr::Reference { .. } => 1,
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

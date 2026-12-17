use super::Scene;
use crate::{BinaryOp, Callee, Expr, MathConstant, TIME_NAME, UnaryOp, Value};

const SUM: u8 = 1;
const PRODUCT: u8 = 2;
const SIGN: u8 = 3;
const POWER: u8 = 4;
const ATOM: u8 = 5;

#[derive(Clone, Debug, PartialEq)]
pub enum FormulaPiece {
    Name(String),
    Text(String),
    Operator(BinaryOp),
    Minus,
}

impl Scene {
    pub fn formula(&self, expr: &Expr) -> Vec<FormulaPiece> {
        let mut pieces = Vec::new();
        self.write(expr, &mut pieces);
        pieces
    }

    fn write(&self, expr: &Expr, pieces: &mut Vec<FormulaPiece>) {
        match expr {
            Expr::Constant(Value::Real(x)) => pieces.push(FormulaPiece::Text(x.to_string())),
            Expr::Constant(value @ (Value::Complex(_) | Value::Vector(_))) => {
                self.write(&spelled(value), pieces);
            }
            Expr::MathConstant(constant) => {
                pieces.push(FormulaPiece::Name(constant.name().to_string()));
            }
            Expr::Reference { object, property } => {
                let name = self.objects.get(object).map(|o| o.name.clone());
                let name = name.map_or(FormulaPiece::Text("?".to_string()), FormulaPiece::Name);
                match property.function_name() {
                    Some(function) => {
                        pieces.push(FormulaPiece::Text(format!("{function}(")));
                        pieces.push(name);
                        pieces.push(FormulaPiece::Text(")".to_string()));
                    }
                    None => pieces.push(name),
                }
            }
            Expr::Variable(name) => pieces.push(FormulaPiece::Name(name.clone())),
            Expr::Time => pieces.push(FormulaPiece::Text(TIME_NAME.to_string())),
            Expr::Unary {
                op: UnaryOp::Neg,
                arg,
            } => {
                pieces.push(FormulaPiece::Minus);
                let operand = self.formula(arg);
                let wrapped = precedence(arg) < SIGN || starts_with_minus(&operand);
                wrap_if(wrapped, operand, pieces);
            }
            Expr::Binary { op, left, right } => self.write_binary(*op, left, right, pieces),
            Expr::Call { callee, args } => {
                match callee {
                    Callee::BuiltIn(function) => {
                        pieces.push(FormulaPiece::Text(function.name().to_string()));
                    }
                    Callee::User(id) => match self.objects.get(id) {
                        Some(object) => pieces.push(FormulaPiece::Name(object.name.clone())),
                        None => pieces.push(FormulaPiece::Text("?".to_string())),
                    },
                }
                self.write_list(args.iter(), pieces);
            }
            Expr::Vector { x, y, z } => {
                if matches!(**z, Expr::Constant(Value::Real(z)) if z == 0.0) {
                    self.write_list([x, y].into_iter().map(|c| &**c), pieces);
                } else {
                    self.write_list([x, y, z].into_iter().map(|c| &**c), pieces);
                }
            }
        }
    }

    fn write_binary(
        &self,
        op: BinaryOp,
        left: &Expr,
        right: &Expr,
        pieces: &mut Vec<FormulaPiece>,
    ) {
        let level = binary_precedence(op);
        let left_pieces = self.formula(left);
        let right_pieces = self.formula(right);
        let left_wrapped = match op {
            BinaryOp::Pow => precedence(left) <= level,
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div => {
                precedence(left) < level
            }
        };
        let right_wrapped = starts_with_minus(&right_pieces)
            || match op {
                BinaryOp::Pow => precedence(right) < level,
                BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div => {
                    precedence(right) <= level
                }
            };
        let implicit = op == BinaryOp::Mul
            && matches!(left, Expr::Constant(Value::Real(x)) if x.is_finite())
            && (right_wrapped || can_follow_a_number(&right_pieces));
        wrap_if(left_wrapped, left_pieces, pieces);
        if !implicit {
            pieces.push(FormulaPiece::Operator(op));
        }
        wrap_if(right_wrapped, right_pieces, pieces);
    }

    fn write_list<'a>(
        &self,
        items: impl Iterator<Item = &'a Expr>,
        pieces: &mut Vec<FormulaPiece>,
    ) {
        pieces.push(FormulaPiece::Text("(".to_string()));
        for (index, item) in items.enumerate() {
            if index > 0 {
                pieces.push(FormulaPiece::Text(", ".to_string()));
            }
            self.write(item, pieces);
        }
        pieces.push(FormulaPiece::Text(")".to_string()));
    }
}

pub fn formula_text(pieces: &[FormulaPiece]) -> String {
    pieces
        .iter()
        .map(|piece| match piece {
            FormulaPiece::Name(text) | FormulaPiece::Text(text) => text.as_str(),
            FormulaPiece::Operator(op) => match op {
                BinaryOp::Add => " + ",
                BinaryOp::Sub => " - ",
                BinaryOp::Mul => "*",
                BinaryOp::Div => " / ",
                BinaryOp::Pow => "^",
            },
            FormulaPiece::Minus => "-",
        })
        .collect()
}

fn spelled(value: &Value) -> Expr {
    let real = |x: f64| Expr::Constant(Value::Real(x));
    match value {
        Value::Real(x) => real(*x),
        Value::Complex(z) => {
            let i = Expr::MathConstant(MathConstant::I);
            let imaginary = |im: f64| {
                if im == 1.0 {
                    i.clone()
                } else {
                    Expr::Binary {
                        op: BinaryOp::Mul,
                        left: Box::new(real(im)),
                        right: Box::new(i.clone()),
                    }
                }
            };
            if z.re == 0.0 {
                return if z.im == -1.0 {
                    Expr::Unary {
                        op: UnaryOp::Neg,
                        arg: Box::new(i),
                    }
                } else {
                    imaginary(z.im)
                };
            }
            let (op, im) = if z.im.is_sign_negative() {
                (BinaryOp::Sub, -z.im)
            } else {
                (BinaryOp::Add, z.im)
            };
            Expr::Binary {
                op,
                left: Box::new(real(z.re)),
                right: Box::new(imaginary(im)),
            }
        }
        Value::Vector(v) => Expr::Vector {
            x: Box::new(real(v.x)),
            y: Box::new(real(v.y)),
            z: Box::new(real(v.z)),
        },
    }
}

fn precedence(expr: &Expr) -> u8 {
    match expr {
        Expr::Constant(Value::Real(x)) => {
            if x.is_sign_negative() {
                SIGN
            } else {
                ATOM
            }
        }
        Expr::Constant(value @ Value::Complex(_)) => precedence(&spelled(value)),
        Expr::Constant(Value::Vector(_))
        | Expr::MathConstant(_)
        | Expr::Reference { .. }
        | Expr::Variable(_)
        | Expr::Time
        | Expr::Call { .. }
        | Expr::Vector { .. } => ATOM,
        Expr::Unary { .. } => SIGN,
        Expr::Binary { op, .. } => binary_precedence(*op),
    }
}

fn binary_precedence(op: BinaryOp) -> u8 {
    match op {
        BinaryOp::Add | BinaryOp::Sub => SUM,
        BinaryOp::Mul | BinaryOp::Div => PRODUCT,
        BinaryOp::Pow => POWER,
    }
}

fn starts_with_minus(pieces: &[FormulaPiece]) -> bool {
    match pieces.first() {
        Some(FormulaPiece::Minus) => true,
        Some(FormulaPiece::Text(text)) => text.starts_with('-'),
        Some(FormulaPiece::Name(_) | FormulaPiece::Operator(_)) | None => false,
    }
}

fn can_follow_a_number(pieces: &[FormulaPiece]) -> bool {
    match pieces.first() {
        Some(FormulaPiece::Name(_)) => true,
        Some(FormulaPiece::Text(text)) => {
            text.starts_with(|c: char| c.is_ascii_alphabetic() || c == '(')
        }
        Some(FormulaPiece::Minus | FormulaPiece::Operator(_)) | None => false,
    }
}

fn wrap_if(wrapped: bool, operand: Vec<FormulaPiece>, pieces: &mut Vec<FormulaPiece>) {
    if wrapped {
        pieces.push(FormulaPiece::Text("(".to_string()));
        pieces.extend(operand);
        pieces.push(FormulaPiece::Text(")".to_string()));
    } else {
        pieces.extend(operand);
    }
}

#[cfg(test)]
mod tests;

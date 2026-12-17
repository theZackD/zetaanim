use crate::names::append_name;
use eframe::egui;
use egui::text::{LayoutJob, TextFormat};
use zl_scene::{BinaryOp, FormulaPiece};

pub fn formula_job(pieces: &[FormulaPiece], format: &TextFormat) -> LayoutJob {
    let mut job = LayoutJob::default();
    for piece in pieces {
        match piece {
            FormulaPiece::Name(name) => append_name(&mut job, name, format),
            FormulaPiece::Text(text) => job.append(&text.replace('-', "−"), 0.0, format.clone()),
            FormulaPiece::Operator(op) => job.append(operator(*op), 0.0, format.clone()),
            FormulaPiece::Minus => job.append("−", 0.0, format.clone()),
        }
    }
    job
}

fn operator(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => " + ",
        BinaryOp::Sub => " − ",
        BinaryOp::Mul => "·",
        BinaryOp::Div => " / ",
        BinaryOp::Pow => "^",
    }
}

#[cfg(test)]
mod tests;

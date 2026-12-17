use super::*;
use egui::epaint::text::ByteRangeExt;

fn shown(pieces: &[FormulaPiece]) -> String {
    let format = TextFormat::default();
    formula_job(pieces, &format).text
}

fn name(text: &str) -> FormulaPiece {
    FormulaPiece::Name(text.to_string())
}

fn text(text: &str) -> FormulaPiece {
    FormulaPiece::Text(text.to_string())
}

#[test]
fn names_and_constants_are_shown_with_symbols() {
    assert_eq!(shown(&[text("2"), name("pi")]), "2π");
    assert_eq!(
        shown(&[
            name("C"),
            FormulaPiece::Operator(BinaryOp::Add),
            text("0.3"),
            FormulaPiece::Operator(BinaryOp::Mul),
            name("alpha"),
        ]),
        "C + 0.3·α"
    );
}

#[test]
fn every_minus_sign_is_the_typographic_one() {
    assert_eq!(
        shown(&[
            name("x"),
            FormulaPiece::Operator(BinaryOp::Sub),
            text("("),
            FormulaPiece::Minus,
            name("y"),
            text(")"),
            FormulaPiece::Operator(BinaryOp::Pow),
            text("-2.5"),
        ]),
        "x − (−y)^−2.5"
    );
    assert_eq!(
        shown(&[text("a"), FormulaPiece::Operator(BinaryOp::Div), text("b")]),
        "a / b"
    );
}

#[test]
fn a_subscript_in_a_formula_is_smaller() {
    let format = TextFormat::default();
    let job = formula_job(
        &[name("A_1"), FormulaPiece::Operator(BinaryOp::Add)],
        &format,
    );
    let sizes: Vec<(&str, f32)> = job
        .sections
        .iter()
        .map(|section| {
            (
                section.byte_range.slice(&job.text),
                section.format.font_id.size,
            )
        })
        .collect();
    let size = format.font_id.size;
    assert_eq!(sizes, [("A", size), ("1", size * 0.7), (" + ", size)]);
}

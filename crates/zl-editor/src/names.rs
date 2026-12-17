use eframe::egui;
use egui::text::{LayoutJob, TextFormat};
use zl_scene::name_pieces;

const SUBSCRIPT_SCALE: f32 = 0.7;

pub fn name_job(name: &str, format: &TextFormat) -> LayoutJob {
    let mut job = LayoutJob {
        break_on_newline: false,
        ..LayoutJob::default()
    };
    append_name(&mut job, name, format);
    job
}

pub fn append_name(job: &mut LayoutJob, name: &str, format: &TextFormat) {
    for piece in name_pieces(name) {
        let mut piece_format = format.clone();
        if piece.subscript {
            piece_format.font_id.size *= SUBSCRIPT_SCALE;
            piece_format.valign = egui::Align::BOTTOM;
        }
        job.append(&piece.text, 0.0, piece_format);
    }
}

pub fn plain_name(name: &str) -> String {
    name_pieces(name)
        .into_iter()
        .map(|piece| {
            if !piece.subscript {
                return piece.text;
            }
            piece
                .text
                .chars()
                .map(plain_subscript)
                .collect::<Option<String>>()
                .unwrap_or(format!("_{}", piece.text))
        })
        .collect()
}

fn plain_subscript(letter: char) -> Option<char> {
    letter
        .to_digit(10)
        .and_then(|digit| char::from_u32('₀' as u32 + digit))
}

#[cfg(test)]
mod tests;

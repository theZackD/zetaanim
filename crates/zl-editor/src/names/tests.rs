use super::*;
use egui::epaint::text::ByteRangeExt;

fn sections(job: &LayoutJob) -> Vec<(String, f32)> {
    job.sections
        .iter()
        .map(|section| {
            (
                section.byte_range.slice(&job.text).to_string(),
                section.format.font_id.size,
            )
        })
        .collect()
}

#[test]
fn a_subscript_is_written_smaller_after_the_name() {
    let format = TextFormat::simple(egui::FontId::proportional(20.0), egui::Color32::RED);
    let job = name_job("A'_1", &format);
    assert_eq!(
        sections(&job),
        vec![("A′".to_string(), 20.0), ("1".to_string(), 14.0)]
    );
    assert!(
        job.sections
            .iter()
            .all(|section| section.format.color == egui::Color32::RED)
    );
    assert!(!job.break_on_newline);
}

#[test]
fn a_name_continues_a_longer_text() {
    let format = TextFormat::simple(egui::FontId::proportional(10.0), egui::Color32::RED);
    let mut job = LayoutJob::default();
    job.append("Step 1 · ", 0.0, format.clone());
    append_name(&mut job, "u_alpha", &format);
    job.append(" → 2", 0.0, format);
    assert_eq!(
        sections(&job),
        vec![
            ("Step 1 · u".to_string(), 10.0),
            ("α".to_string(), 7.0),
            (" → 2".to_string(), 10.0)
        ]
    );
}

#[test]
fn a_plain_name_uses_unicode_subscripts_only_for_digits() {
    assert_eq!(plain_name("A_1"), "A₁");
    assert_eq!(plain_name("A'_12"), "A′₁₂");
    assert_eq!(plain_name("[A_1B_2]"), "[A₁B₂]");
    assert_eq!(plain_name("u_n"), "u_n");
    assert_eq!(plain_name("u_n1"), "u_n1");
    assert_eq!(plain_name("u_beta"), "u_β");
    assert_eq!(plain_name("alpha"), "α");
    assert_eq!(plain_name("x axis"), "x axis");
}

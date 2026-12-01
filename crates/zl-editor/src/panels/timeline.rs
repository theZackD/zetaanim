use crate::theme::TimelineStyle;
use eframe::egui;
use egui::{Color32, Pos2, Rect};

struct Step {
    animation: f32,
    pause: f32,
    chips: Vec<&'static str>,
}

impl Step {
    fn duration(&self) -> f32 {
        self.animation + self.pause
    }
}

pub struct Timeline {
    time: f32,
    steps: Vec<Step>,
}

impl Timeline {
    pub fn new() -> Self {
        Timeline {
            time: 0.0,
            steps: vec![
                Step {
                    animation: 0.0,
                    pause: 0.5,
                    chips: vec![],
                },
                Step {
                    animation: 10.0,
                    pause: 0.5,
                    chips: vec!["α → 4π · 10 s · linéaire"],
                },
                Step {
                    animation: 3.0,
                    pause: 0.5,
                    chips: vec!["merge → 1 · 3 s · doux"],
                },
                Step {
                    animation: 2.5,
                    pause: 2.0,
                    chips: vec![
                        "Caméra · centre → bloc · 2,5 s",
                        "Caméra · étendue → 5,53 · 2,5 s",
                    ],
                },
            ],
        }
    }

    fn duration(&self) -> f32 {
        let mut total = 0.0;
        for step in &self.steps {
            total += step.duration();
        }
        total
    }
}

const SIDE_MARGIN: f32 = 22.0;
const RULER_HEIGHT: f32 = 28.0;
const CARDS_TOP: f32 = 40.0;
const NARROW_CARD: f32 = 60.0;

pub fn show(ui: &mut egui::Ui, timeline: &mut Timeline, style: &TimelineStyle) {
    let duration = timeline.duration();
    ui.label(format!(
        "{} / {} s",
        seconds(timeline.time),
        seconds(duration)
    ));
    let (track, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
    let area = track.rect.shrink2(egui::vec2(SIDE_MARGIN, 0.0));
    if area.width() <= 0.0 || duration <= 0.0 {
        return;
    }
    let px_per_second = area.width() / duration;
    if let Some(pointer) = track.interact_pointer_pos() {
        timeline.time = ((pointer.x - area.left()) / px_per_second).clamp(0.0, duration);
    }
    if track.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let ruler_bottom = area.top() + RULER_HEIGHT;
    painter.hline(area.x_range(), ruler_bottom, (1.0, style.baseline));
    let label_every = if px_per_second >= 28.0 { 1 } else { 5 };
    for second in 0..=(duration as u32) {
        let x = area.left() + second as f32 * px_per_second;
        let tick_height = if second % 5 == 0 { 12.0 } else { 6.0 };
        painter.vline(
            x,
            (ruler_bottom - tick_height)..=ruler_bottom,
            (1.0, style.muted),
        );
        if second % label_every == 0 {
            let label = if second == 0 {
                "0 s".to_string()
            } else {
                second.to_string()
            };
            painter.text(
                egui::pos2(x + 5.0, area.top() + 3.0),
                egui::Align2::LEFT_TOP,
                label,
                egui::FontId::proportional(10.5),
                style.muted,
            );
        }
    }

    let mut start = 0.0;
    let mut animated = 0;
    let last = timeline.steps.len().saturating_sub(1);
    for (index, step) in timeline.steps.iter().enumerate() {
        let end = start + step.duration();
        let color = style.steps[animated % style.steps.len()];
        if step.animation > 0.0 {
            animated += 1;
        }
        let active = timeline.time >= start && (timeline.time < end || index == last);
        let card = Rect::from_min_max(
            egui::pos2(
                area.left() + start * px_per_second + 2.0,
                area.top() + CARDS_TOP,
            ),
            egui::pos2(area.left() + end * px_per_second - 2.0, area.bottom() - 2.0),
        );
        draw_step(&painter, card, step, index + 1, color, active, style);
        start = end;
    }

    let x = area.left() + timeline.time * px_per_second;
    painter.vline(x, area.y_range(), (2.0, style.playhead));
    let knob =
        egui::Rect::from_center_size(egui::pos2(x, area.top() + 5.5), egui::vec2(11.0, 11.0));
    let knob_corners = egui::CornerRadius {
        nw: 2,
        ne: 2,
        sw: 0,
        se: 0,
    };
    painter.rect_filled(knob, knob_corners, style.playhead);
}

fn draw_step(
    painter: &egui::Painter,
    card: Rect,
    step: &Step,
    number: usize,
    color: Color32,
    active: bool,
    style: &TimelineStyle,
) {
    if card.width() <= 0.0 || card.height() <= 0.0 {
        return;
    }
    painter.rect_filled(card, 2.0, style.card);
    let border = if active {
        (2.0, style.card_active)
    } else {
        (1.0, style.card_border)
    };
    painter.rect_stroke(card, 2.0, border, egui::StrokeKind::Inside);

    let inside = painter.with_clip_rect(card.shrink(1.0));
    let narrow = card.width() < NARROW_CARD;
    let title = if narrow {
        number.to_string()
    } else {
        format!("Étape {number}")
    };
    let text_font = egui::FontId::proportional(12.0);
    inside.text(
        card.left_top() + egui::vec2(9.0, 8.0),
        egui::Align2::LEFT_TOP,
        title,
        text_font.clone(),
        style.text,
    );
    if !narrow {
        inside.text(
            card.right_top() + egui::vec2(-9.0, 8.0),
            egui::Align2::RIGHT_TOP,
            format!("{} s", seconds_short(step.duration())),
            egui::FontId::monospace(12.0),
            style.muted,
        );
        let mut chip_top = card.top() + 28.0;
        for chip in &step.chips {
            let galley = inside.layout_no_wrap(chip.to_string(), text_font.clone(), style.text);
            let chip_rect = Rect::from_min_size(
                egui::pos2(card.left() + 9.0, chip_top),
                galley.size() + egui::vec2(31.0, 4.0),
            );
            inside.rect_filled(chip_rect, 2.0, style.card);
            inside.rect_stroke(
                chip_rect,
                2.0,
                (1.0, style.chip_border),
                egui::StrokeKind::Inside,
            );
            inside.circle_filled(
                Pos2::new(chip_rect.left() + 12.0, chip_rect.center().y),
                4.0,
                color,
            );
            inside.galley(
                chip_rect.left_top() + egui::vec2(23.0, 2.0),
                galley,
                style.text,
            );
            chip_top = chip_rect.bottom() + 6.0;
        }
    }

    let bar = Rect::from_min_max(
        egui::pos2(card.left() + 9.0, card.bottom() - 15.0),
        egui::pos2(card.right() - 9.0, card.bottom() - 9.0),
    );
    if bar.width() > 0.0 {
        inside.rect_filled(bar, 0.0, style.bar);
        let share = step.animation / step.duration();
        let mut fill = bar;
        fill.set_width(bar.width() * share);
        inside.rect_filled(fill, 0.0, color);
    }
}

fn seconds(value: f32) -> String {
    format!("{value:.2}").replace('.', ",")
}

fn seconds_short(value: f32) -> String {
    format!("{value:.1}").replace('.', ",")
}

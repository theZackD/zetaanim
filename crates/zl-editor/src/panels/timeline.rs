use crate::playback::Playback;
use crate::theme::{TimelineStyle, strong_family};
use eframe::egui;
use egui::{Color32, Pos2, Rect};
use zl_scene::{Animation, Easing, Property, Scene, Step, Value};

const SIDE_MARGIN: f32 = 22.0;
const RULER_HEIGHT: f32 = 28.0;
const CARDS_TOP: f32 = 40.0;
const CARD_PADDING: f32 = 9.0;
const TITLE_GAP: f32 = 8.0;
const TRANSPORT_HEIGHT: f32 = 40.0;
const MIN_CARD_WIDTH: f32 = 8.0;
const LABEL_SPACING: f32 = 50.0;
const MIN_TICK_SPACING: f32 = 8.0;
const LABEL_STEPS: [f64; 12] = [
    0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0, 120.0, 300.0,
];

#[derive(Clone, Copy)]
struct Card {
    rect: Rect,
    number: usize,
    color: Color32,
    active: bool,
}

enum Icon {
    Play,
    Pause,
    ToStart,
}

pub fn show(ui: &mut egui::Ui, playback: &mut Playback, scene: &Scene, style: &TimelineStyle) {
    let steps = &scene.timeline().steps;
    let duration = scene.duration();
    let current = current_step(steps, playback.time());
    transport(ui, playback, scene, current, style, duration);
    let (track, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
    let area = track.rect.shrink2(egui::vec2(SIDE_MARGIN, 0.0));
    if area.width() <= 0.0 || duration <= 0.0 {
        return;
    }
    let px_per_second = area.width() / duration as f32;
    if let Some(pointer) = track.interact_pointer_pos() {
        let fraction = f64::from((pointer.x - area.left()) / area.width());
        playback.seek(fraction * duration, duration);
    }
    if track.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    draw_ruler(&painter, area, duration, px_per_second, style);

    let mut start = 0.0;
    let mut animated = 0;
    for (index, step) in steps.iter().enumerate() {
        let end = start + step.duration();
        let color = style.steps[animated % style.steps.len()];
        if step.animation_duration() > 0.0 {
            animated += 1;
        }
        let mut left = area.left() + start as f32 * px_per_second + 2.0;
        let mut right = area.left() + end as f32 * px_per_second - 2.0;
        if right - left < MIN_CARD_WIDTH {
            let middle = (left + right) / 2.0;
            left = middle - MIN_CARD_WIDTH / 2.0;
            right = middle + MIN_CARD_WIDTH / 2.0;
        }
        let card = Card {
            rect: Rect::from_min_max(
                egui::pos2(left, area.top() + CARDS_TOP),
                egui::pos2(right, area.bottom() - 2.0),
            ),
            number: index + 1,
            color,
            active: index == current,
        };
        draw_step(&painter, card, step, scene, style);
        start = end;
    }

    let x = area.left() + playback.time() as f32 * px_per_second;
    painter.vline(x, area.y_range(), (2.0, style.playhead));
    let knob =
        egui::Rect::from_center_size(egui::pos2(x, area.top() + 5.5), egui::vec2(11.0, 11.0));
    let knob_corners = egui::CornerRadius {
        nw: style.corner_radius,
        ne: style.corner_radius,
        sw: 0,
        se: 0,
    };
    painter.rect_filled(knob, knob_corners, style.playhead);
}

fn transport(
    ui: &mut egui::Ui,
    playback: &mut Playback,
    scene: &Scene,
    current: usize,
    style: &TimelineStyle,
    duration: f64,
) {
    let size = egui::vec2(ui.available_width(), TRANSPORT_HEIGHT);
    let (strip, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let painter = ui.painter_at(strip);
    painter.rect_filled(strip, 0.0, style.transport);
    painter.hline(strip.x_range(), strip.bottom() - 0.5, (1.0, style.line));
    let middle = strip.center().y;

    let play_rect = Rect::from_center_size(
        egui::pos2(strip.left() + 25.0, middle),
        egui::vec2(30.0, 30.0),
    );
    let play = ui.interact(
        play_rect,
        ui.make_persistent_id("play"),
        egui::Sense::click(),
    );
    let play_fill = if play.hovered() {
        style.button_hover
    } else {
        style.button
    };
    painter.rect_filled(play_rect, style.corner_radius, play_fill);
    let play_icon = if playback.playing() {
        Icon::Pause
    } else {
        Icon::Play
    };
    draw_icon(&painter, play_rect.center(), play_icon, style.text);
    if play.clicked() {
        playback.toggle(duration);
    }

    let start_rect = Rect::from_center_size(
        egui::pos2(play_rect.right() + 21.0, middle),
        egui::vec2(26.0, 26.0),
    );
    let to_start = ui.interact(
        start_rect,
        ui.make_persistent_id("to_start"),
        egui::Sense::click(),
    );
    if to_start.hovered() {
        painter.rect_filled(start_rect, style.corner_radius, style.icon_hover);
    }
    draw_icon(&painter, start_rect.center(), Icon::ToStart, style.text);
    if to_start.clicked() {
        playback.seek(0.0, duration);
    }

    let time_font = egui::FontId::monospace(12.5);
    let widest = format!("{} s / {} s", seconds(duration), seconds(duration));
    let time_width = painter
        .layout_no_wrap(widest, time_font.clone(), style.text)
        .size()
        .x;
    let time_text = format!("{} s / {} s", seconds(playback.time()), seconds(duration));
    painter.text(
        egui::pos2(start_rect.right() + 10.0, middle),
        egui::Align2::LEFT_CENTER,
        time_text,
        time_font,
        style.text,
    );

    let separator = start_rect.right() + 10.0 + time_width + 10.0;
    painter.vline(separator, strip.y_range(), (1.0, style.line));
    let steps = &scene.timeline().steps;
    if let Some(step) = steps.get(current) {
        let step_text = format!(
            "Étape {} sur {} · {}",
            current + 1,
            steps.len(),
            summary(step, scene)
        );
        painter.text(
            egui::pos2(separator + 14.0, middle),
            egui::Align2::LEFT_CENTER,
            step_text,
            egui::FontId::proportional(12.5),
            style.muted,
        );
    }
}

fn draw_icon(painter: &egui::Painter, center: Pos2, icon: Icon, color: Color32) {
    let at = |x: f32, y: f32| center + egui::vec2(x, y);
    match icon {
        Icon::Play => {
            painter.add(egui::Shape::convex_polygon(
                vec![at(-4.0, -6.0), at(6.0, 0.0), at(-4.0, 6.0)],
                color,
                egui::Stroke::NONE,
            ));
        }
        Icon::Pause => {
            painter.rect_filled(
                Rect::from_min_max(at(-5.0, -6.0), at(-1.5, 6.0)),
                0.0,
                color,
            );
            painter.rect_filled(Rect::from_min_max(at(1.5, -6.0), at(5.0, 6.0)), 0.0, color);
        }
        Icon::ToStart => {
            painter.rect_filled(
                Rect::from_min_max(at(-6.0, -6.0), at(-3.5, 6.0)),
                0.0,
                color,
            );
            painter.add(egui::Shape::convex_polygon(
                vec![at(6.0, -6.0), at(6.0, 6.0), at(-3.5, 0.0)],
                color,
                egui::Stroke::NONE,
            ));
        }
    }
}

fn draw_step(
    painter: &egui::Painter,
    card: Card,
    step: &Step,
    scene: &Scene,
    style: &TimelineStyle,
) {
    let Card {
        rect: card,
        number,
        color,
        active,
    } = card;
    if card.width() <= 0.0 || card.height() <= 0.0 {
        return;
    }
    painter.rect_filled(card, style.corner_radius, style.card);
    let border = if active {
        (style.active_border_width, style.card_active)
    } else {
        (style.border_width, style.card_border)
    };
    painter.rect_stroke(card, style.corner_radius, border, egui::StrokeKind::Inside);

    let inside = painter.with_clip_rect(card.shrink(1.0));
    let room = card.width() - 2.0 * CARD_PADDING;
    let title_font = egui::FontId::new(12.0, strong_family());
    let full_title =
        inside.layout_no_wrap(format!("Étape {number}"), title_font.clone(), style.text);
    let duration = inside.layout_no_wrap(
        format!("{} s", seconds_short(step.duration())),
        egui::FontId::monospace(12.0),
        style.muted,
    );
    let title_fits = full_title.size().x <= room;
    let duration_fits = full_title.size().x + TITLE_GAP + duration.size().x <= room;
    let title = if title_fits {
        full_title
    } else {
        inside.layout_no_wrap(number.to_string(), title_font, style.text)
    };
    let text_top = card.top() + 8.0;
    inside.galley(
        egui::pos2(card.left() + CARD_PADDING, text_top),
        title,
        style.text,
    );
    if duration_fits {
        let duration_left = card.right() - CARD_PADDING - duration.size().x;
        inside.galley(egui::pos2(duration_left, text_top), duration, style.muted);
    }

    let bar = Rect::from_min_max(
        egui::pos2(
            card.left() + CARD_PADDING,
            card.bottom() - CARD_PADDING - 6.0,
        ),
        egui::pos2(card.right() - CARD_PADDING, card.bottom() - CARD_PADDING),
    );
    if title_fits {
        let text_font = egui::FontId::proportional(12.0);
        let mut chip_top = card.top() + 28.0;
        for animation in &step.animations {
            let chip = chip_text(animation, scene);
            let galley = inside.layout_no_wrap(chip, text_font.clone(), style.text);
            let chip_rect = Rect::from_min_max(
                egui::pos2(card.left() + CARD_PADDING, chip_top),
                egui::pos2(
                    card.right() - CARD_PADDING,
                    chip_top + galley.size().y + 6.0,
                ),
            );
            if chip_rect.bottom() > bar.top() - 6.0 {
                break;
            }
            inside.rect_filled(chip_rect, style.corner_radius, style.card);
            inside.rect_stroke(
                chip_rect,
                style.corner_radius,
                (style.border_width, style.chip_border),
                egui::StrokeKind::Inside,
            );
            inside.circle_filled(
                Pos2::new(chip_rect.left() + 12.0, chip_rect.center().y),
                4.0,
                color,
            );
            inside.galley(
                chip_rect.left_top() + egui::vec2(23.0, 3.0),
                galley,
                style.text,
            );
            chip_top = chip_rect.bottom() + 6.0;
        }
    }

    if bar.width() > 0.0 {
        inside.rect_filled(bar, 0.0, style.bar);
        let share = if step.duration() > 0.0 {
            (step.animation_duration() / step.duration()) as f32
        } else {
            0.0
        };
        let mut fill = bar;
        fill.set_width(bar.width() * share);
        inside.rect_filled(fill, 0.0, color);
    }
}

fn seconds(value: f64) -> String {
    format!("{value:.2}").replace('.', ",")
}

fn seconds_short(value: f64) -> String {
    format!("{value:.1}").replace('.', ",")
}

fn current_step(steps: &[Step], time: f64) -> usize {
    let mut start = 0.0;
    for (index, step) in steps.iter().enumerate() {
        let end = start + step.duration();
        if time < end {
            return index;
        }
        start = end;
    }
    steps.len().saturating_sub(1)
}

fn summary(step: &Step, scene: &Scene) -> String {
    if step.animations.is_empty() {
        return "pause".to_string();
    }
    let mut parts = Vec::new();
    for animation in &step.animations {
        parts.push(format!(
            "{} → {}",
            target(animation, scene),
            value_text(&animation.to)
        ));
    }
    parts.join(", ")
}

fn chip_text(animation: &Animation, scene: &Scene) -> String {
    let mut text = format!(
        "{} → {} · {} s",
        target(animation, scene),
        value_text(&animation.to),
        number(animation.effective_duration())
    );
    let delay = animation.effective_delay();
    if delay > 0.0 {
        text.push_str(&format!(" · après {} s", number(delay)));
    }
    text.push_str(&format!(
        " · {}",
        easing_label(animation.easing.effective())
    ));
    text
}

fn target(animation: &Animation, scene: &Scene) -> String {
    let name = scene
        .get(animation.object)
        .map_or("?", |object| object.name.as_str());
    match property_label(animation.property) {
        Some(property) => format!("{name} · {property}"),
        None => name.to_string(),
    }
}

fn property_label(property: Property) -> Option<&'static str> {
    match property {
        Property::Value => None,
        Property::Position => Some("position"),
        Property::Start => Some("début"),
        Property::End => Some("fin"),
        Property::Center => Some("centre"),
        Property::Radius => Some("rayon"),
        Property::Extent => Some("étendue"),
    }
}

fn value_text(value: &Value) -> String {
    match value {
        Value::Real(real) => number(*real),
        Value::Complex(z) if z.im < 0.0 => format!("{} − {} i", number(z.re), number(-z.im)),
        Value::Complex(z) => format!("{} + {} i", number(z.re), number(z.im)),
        Value::Vector(v) if v.z != 0.0 => {
            format!("({} ; {} ; {})", number(v.x), number(v.y), number(v.z))
        }
        Value::Vector(v) => format!("({} ; {})", number(v.x), number(v.y)),
    }
}

fn easing_label(easing: Easing) -> String {
    let label = match easing {
        Easing::Linear => "Linéaire",
        Easing::Smooth => "Doux",
        Easing::InSine => "Sinus : entrée",
        Easing::OutSine => "Sinus : sortie",
        Easing::InOutSine => "Sinus : entrée et sortie",
        Easing::InQuad => "Quadratique : entrée",
        Easing::OutQuad => "Quadratique : sortie",
        Easing::InOutQuad => "Quadratique : entrée et sortie",
        Easing::InCubic => "Cubique : entrée",
        Easing::OutCubic => "Cubique : sortie",
        Easing::InOutCubic => "Cubique : entrée et sortie",
        Easing::InExpo => "Exponentielle : entrée",
        Easing::OutExpo => "Exponentielle : sortie",
        Easing::InOutExpo => "Exponentielle : entrée et sortie",
        Easing::InBack => "Recul : entrée",
        Easing::OutBack => "Recul : sortie",
        Easing::InOutBack => "Recul : entrée et sortie",
        Easing::InElastic => "Élastique : entrée",
        Easing::OutElastic => "Élastique : sortie",
        Easing::InOutElastic => "Élastique : entrée et sortie",
        Easing::InBounce => "Rebond : entrée",
        Easing::OutBounce => "Rebond : sortie",
        Easing::InOutBounce => "Rebond : entrée et sortie",
        Easing::ThereAndBack => "Aller-retour",
        Easing::ThereAndBackPause { pause_ratio } => {
            return format!(
                "Aller-retour avec pause ({} %)",
                number(pause_ratio * 100.0)
            );
        }
        Easing::RushInto => "Élan vers",
        Easing::RushFrom => "Élan depuis",
        Easing::DoubleSmooth => "Double doux",
        Easing::Wiggle { wiggles } => return format!("Tremblement ({} fois)", number(wiggles)),
        Easing::Lingering => "Lent à partir",
    };
    label.to_string()
}

fn number(value: f64) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    let text = if text == "-0" { "0" } else { text };
    text.replace('.', ",")
}

fn draw_ruler(
    painter: &egui::Painter,
    area: Rect,
    duration: f64,
    px_per_second: f32,
    style: &TimelineStyle,
) {
    let ruler_bottom = area.top() + RULER_HEIGHT;
    painter.hline(area.x_range(), ruler_bottom, (1.0, style.baseline));
    let major = label_step(px_per_second);
    let divisions = minor_divisions(major as f32 * px_per_second);
    let minor = major / f64::from(divisions);
    let count = (duration / minor + 0.001).floor() as u32;
    for index in 0..=count {
        let time = f64::from(index) * minor;
        let x = area.left() + time as f32 * px_per_second;
        let is_major = index % divisions == 0;
        let tick_height = if is_major { 12.0 } else { 6.0 };
        painter.vline(
            x,
            (ruler_bottom - tick_height)..=ruler_bottom,
            (1.0, style.muted),
        );
        if is_major {
            let label = if index == 0 {
                "0 s".to_string()
            } else {
                number(time)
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
}

fn label_step(px_per_second: f32) -> f64 {
    for step in LABEL_STEPS {
        if step as f32 * px_per_second >= LABEL_SPACING {
            return step;
        }
    }
    let mut step = LABEL_STEPS[LABEL_STEPS.len() - 1];
    while step as f32 * px_per_second < LABEL_SPACING {
        step *= 2.0;
    }
    step
}

fn minor_divisions(major_width: f32) -> u32 {
    if major_width / 5.0 >= MIN_TICK_SPACING {
        5
    } else if major_width / 2.0 >= MIN_TICK_SPACING {
        2
    } else {
        1
    }
}

#[cfg(test)]
mod tests;

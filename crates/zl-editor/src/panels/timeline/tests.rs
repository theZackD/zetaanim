use super::*;
use zl_scene::{Easing, ObjectId, Property, Value};

fn pause(seconds: f64) -> Step {
    Step {
        animations: Vec::new(),
        pause: seconds,
    }
}

#[test]
fn label_step_keeps_labels_at_least_fifty_points_apart() {
    assert_eq!(label_step(1000.0), 0.1);
    assert_eq!(label_step(73.0), 1.0);
    assert_eq!(label_step(10.0), 5.0);
    assert_eq!(label_step(0.1), 600.0);
    let tiny = 0.001;
    assert!(label_step(tiny) as f32 * tiny >= LABEL_SPACING);
}

#[test]
fn minor_ticks_stay_at_least_eight_points_apart() {
    assert_eq!(minor_divisions(73.0), 5);
    assert_eq!(minor_divisions(30.0), 2);
    assert_eq!(minor_divisions(10.0), 1);
}

#[test]
fn chips_mention_the_delay_only_when_there_is_one() {
    let mut animation = Animation {
        object: ObjectId(42),
        property: Property::Radius,
        to: Value::Real(1.0),
        duration: 2.0,
        delay: 0.0,
        easing: Easing::Smooth,
    };
    let scene = Scene::new();
    assert_eq!(
        chip_text(&animation, &scene, Language::French),
        "? · rayon → 1 · 2 s · Doux"
    );
    animation.delay = 0.5;
    assert_eq!(
        chip_text(&animation, &scene, Language::French),
        "? · rayon → 1 · 2 s · après 0,5 s · Doux"
    );
}

#[test]
fn chips_follow_the_language() {
    let animation = Animation {
        object: ObjectId(42),
        property: Property::Radius,
        to: Value::Real(1.5),
        duration: 2.0,
        delay: 0.5,
        easing: Easing::Smooth,
    };
    assert_eq!(
        chip_text(&animation, &Scene::new(), Language::English),
        "? · radius → 1.5 · 2 s · after 0.5 s · Smooth"
    );
}

#[test]
fn chips_show_the_values_the_engine_plays() {
    let animation = Animation {
        object: ObjectId(42),
        property: Property::Radius,
        to: Value::Real(1.0),
        duration: -1.0,
        delay: f64::NAN,
        easing: Easing::Wiggle {
            wiggles: f64::INFINITY,
        },
    };
    let scene = Scene::new();
    assert_eq!(
        chip_text(&animation, &scene, Language::French),
        "? · rayon → 1 · 0 s · Tremblement (0 fois)"
    );
    let huge = Animation {
        duration: 1e300,
        delay: 1e300,
        easing: Easing::ThereAndBackPause { pause_ratio: 2.0 },
        ..animation
    };
    assert_eq!(
        chip_text(&huge, &scene, Language::French),
        "? · rayon → 1 · 86400 s · après 86400 s · Aller-retour avec pause (0 %)"
    );
}

#[test]
fn current_step_is_the_one_under_the_playhead() {
    let steps = vec![pause(0.5), pause(10.5), pause(3.5), pause(4.5)];
    assert_eq!(current_step(&steps, 0.0), 0);
    assert_eq!(current_step(&steps, 0.5), 1);
    assert_eq!(current_step(&steps, 18.9), 3);
    assert_eq!(current_step(&steps, 19.0), 3);
    assert_eq!(current_step(&[], 1.0), 0);
}

#[test]
fn instant_steps_are_never_current() {
    let steps = vec![pause(1.0), pause(0.0), pause(1.0)];
    assert_eq!(current_step(&steps, 1.0), 2);
}

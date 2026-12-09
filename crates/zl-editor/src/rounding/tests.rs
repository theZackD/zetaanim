use super::*;

#[test]
fn positions_are_rounded_to_the_largest_power_of_ten_below_a_screen_point() {
    assert_eq!(round_to(1.23456, 0.0074), 1.235);
    assert_eq!(round_to(1.7000001, 0.05), 1.7);
    assert_eq!(round_to(-3.26159, 0.5), -3.3);
    assert_eq!(round_to(1234.0, 25.0), 1230.0);
    assert_eq!(round_to(1234.0, 250.0), 1200.0);
}

#[test]
fn rounded_positions_have_no_stray_digits() {
    for decimals in 0..=4 {
        let resolution = 10f64.powi(-decimals) * 1.5;
        for step in 0..2000 {
            let value = f64::from(step) * 0.0123457 - 12.0;
            let rounded = round_to(value, resolution);
            let written = format!("{rounded:.0$}", decimals as usize);
            assert_eq!(rounded, written.parse::<f64>().unwrap(), "{value}");
        }
    }
}

#[test]
fn rounding_near_zero_never_gives_minus_zero() {
    let rounded = round_to(-0.0004, 0.01);
    assert_eq!(rounded, 0.0);
    assert!(rounded.is_sign_positive());
}

#[test]
fn an_unusable_resolution_keeps_the_exact_value() {
    for resolution in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(round_to(1.23456, resolution), 1.23456, "{resolution}");
    }
}

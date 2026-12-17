use zl_scene::{EvaluatedScene, ObjectId, Scene};

pub fn round_to(value: f64, resolution: f64) -> f64 {
    let decimals = -resolution.log10().floor();
    if !decimals.is_finite() {
        return value;
    }
    let decimals = decimals as i32;
    let rounded = if decimals >= 0 {
        let scale = 10f64.powi(decimals);
        (value * scale).round() / scale
    } else {
        let step = 10f64.powi(-decimals);
        (value / step).round() * step
    };
    if !rounded.is_finite() {
        value
    } else if rounded == 0.0 {
        0.0
    } else {
        rounded
    }
}

pub fn round_parameter(
    scene: &Scene,
    evaluated: &EvaluatedScene,
    object: ObjectId,
    parameter: f64,
    point_size: f64,
) -> f64 {
    scene
        .parameter_scale(evaluated, object, parameter)
        .map_or(parameter, |scale| round_to(parameter, point_size / scale))
}

#[cfg(test)]
mod tests;

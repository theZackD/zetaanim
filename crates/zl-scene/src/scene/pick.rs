use super::{EvaluatedScene, Scene};
use crate::{ObjectId, ObjectValue};
use glam::DVec2;

impl Scene {
    pub fn nearest_point(
        &self,
        evaluated: &EvaluatedScene,
        pixel: DVec2,
        tolerance: f64,
    ) -> Option<ObjectId> {
        let camera = self.camera(evaluated);
        let mut nearest: Option<(ObjectId, f64)> = None;
        for id in self.order.iter().rev() {
            let (Some(ObjectValue::Point(position)), Some(object)) =
                (evaluated.values.get(id), self.objects.get(id))
            else {
                continue;
            };
            let Some(center) = camera.to_canvas(*position, &self.canvas) else {
                continue;
            };
            let radius = object.style.point_radius.max(0.0);
            let distance = (center.distance(pixel) - radius).max(0.0);
            if distance <= tolerance && nearest.is_none_or(|(_, best)| distance < best) {
                nearest = Some((*id, distance));
            }
        }
        nearest.map(|(id, _)| id)
    }
}

#[cfg(test)]
mod tests;

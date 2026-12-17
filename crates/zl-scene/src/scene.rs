mod apply;
mod creation;
mod defects;
mod deletion;
mod file;
mod formula;
mod names;
mod pick;
mod reorder;
use crate::{
    Animation, Camera, Canvas, CommandError, Construction, EvalContext, Expr, Object, ObjectId,
    ObjectValue, Step, Timeline,
    draw::{Genre, genre, object_primitive},
};
pub use creation::Creation;
pub use formula::{FormulaPiece, formula_text};
pub use names::{NameError, NamePiece, name_pieces, typed_name};
pub use reorder::Reorder;
use std::collections::{BTreeMap, BTreeSet};
use zl_primitives::Primitive;

#[derive(Default, Clone, PartialEq, Debug)]
pub struct Scene {
    next_id: u64,
    objects: BTreeMap<ObjectId, Object>,
    order: Vec<ObjectId>,
    canvas: Canvas,
    active_camera: Option<ObjectId>,
    timeline: Timeline,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EvaluatedScene {
    pub values: BTreeMap<ObjectId, ObjectValue>,
    pub blocked: BTreeSet<ObjectId>,
    pub time: f64,
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, object: Object) -> ObjectId {
        let obj_id = ObjectId(self.next_id);
        self.next_id += 1;
        let index = self.default_index(&object);
        self.objects.insert(obj_id, object);
        self.order.insert(index, obj_id);
        obj_id
    }

    pub fn default_index(&self, object: &Object) -> usize {
        index_for(&self.order, genre(object), |id| {
            self.objects.get(&id).map(genre)
        })
    }

    pub fn reserve_id(&mut self) -> Result<ObjectId, CommandError> {
        if self.next_id >= file::ID_LIMIT {
            return Err(CommandError::IdsExhausted);
        }
        let id = ObjectId(self.next_id);
        self.next_id += 1;
        Ok(id)
    }

    pub fn free_points_of(&self, roots: &[ObjectId]) -> BTreeSet<ObjectId> {
        let mut free = BTreeSet::new();
        let mut seen = BTreeSet::new();
        let mut waiting = roots.to_vec();
        while let Some(id) = waiting.pop() {
            if !seen.insert(id) {
                continue;
            }
            let Some(object) = self.objects.get(&id) else {
                continue;
            };
            if object.construction.free_position().is_some() {
                free.insert(id);
            }
            waiting.extend(object.construction.dependencies());
        }
        free
    }

    pub fn get(&self, obj_id: ObjectId) -> Option<&Object> {
        self.objects.get(&obj_id)
    }

    pub fn draw_order(&self) -> &[ObjectId] {
        &self.order
    }

    pub fn remove(&mut self, obj_id: ObjectId) -> Option<Object> {
        let object = self.objects.remove(&obj_id)?;
        self.order.retain(|id| *id != obj_id);
        Some(object)
    }

    #[cfg(test)]
    pub(crate) fn assert_order_matches_objects(&self) {
        let listed: BTreeSet<ObjectId> = self.order.iter().copied().collect();
        assert_eq!(listed.len(), self.order.len(), "an object is listed twice");
        assert!(
            listed.iter().eq(self.objects.keys()),
            "the draw order must list exactly the objects"
        );
    }

    fn evaluation_order(&self) -> (Vec<ObjectId>, BTreeSet<ObjectId>) {
        let mut waiting_for: BTreeMap<ObjectId, usize> = BTreeMap::new();
        let mut dependents: BTreeMap<ObjectId, Vec<ObjectId>> = BTreeMap::new();

        for id in self.objects.keys() {
            dependents.insert(*id, Vec::new());
        }

        for (id, obj) in &self.objects {
            let mut c = 0;
            for dep in obj.construction.dependencies() {
                if let Some(list) = dependents.get_mut(&dep) {
                    list.push(*id);
                    c += 1;
                }
            }

            waiting_for.insert(*id, c);
        }

        let mut ready: BTreeSet<ObjectId> = BTreeSet::new();
        for (id, c) in &waiting_for {
            if *c == 0 {
                ready.insert(*id);
            }
        }

        let mut order: Vec<ObjectId> = Vec::new();
        while let Some(id) = ready.pop_first() {
            order.push(id);
            for d in &dependents[&id] {
                if let Some(c) = waiting_for.get_mut(d) {
                    *c -= 1;
                    if *c == 0 {
                        ready.insert(*d);
                    }
                }
            }
        }

        let mut blocked: BTreeSet<ObjectId> = BTreeSet::new();
        for (id, c) in waiting_for {
            if c > 0 {
                blocked.insert(id);
            }
        }

        (order, blocked)
    }

    pub fn evaluate(&self, time: f64) -> EvaluatedScene {
        let (order, blocked) = self.evaluation_order();
        let mut ctx = EvalContext {
            time,
            ..EvalContext::default()
        };
        let started = self.timeline.started(time);
        for id in order {
            if let Some(obj) = self.objects.get(&id)
                && let Some(value) = evaluate_object(&obj.construction, id, &started, &mut ctx)
            {
                ctx.objects.insert(id, value);
            }
        }

        EvaluatedScene {
            values: ctx.objects,
            blocked,
            time,
        }
    }

    pub fn primitives(&self, evaluated: &EvaluatedScene) -> Vec<Primitive> {
        let mut primitives: Vec<Primitive> = Vec::new();
        let camera = self.camera(evaluated);
        let mut ctx = context(evaluated);

        for id in &self.order {
            if let Some(object) = self.objects.get(id)
                && let Some(value) = evaluated.values.get(id)
                && let Some(primitive) =
                    object_primitive(object, value, &camera, &self.canvas, &mut ctx)
            {
                primitives.push(primitive);
            }
        }
        primitives
    }

    pub fn canvas(&self) -> Canvas {
        self.canvas
    }

    pub fn set_canvas(&mut self, canvas: Canvas) {
        self.canvas = canvas;
    }

    pub fn active_camera(&self) -> Option<ObjectId> {
        self.active_camera
    }

    pub fn set_active_camera(&mut self, camera: Option<ObjectId>) {
        self.active_camera = camera;
    }

    pub fn camera(&self, evaluated: &EvaluatedScene) -> Camera {
        if let Some(id) = self.active_camera
            && let Some(ObjectValue::Camera { center, extent }) = evaluated.values.get(&id)
        {
            let camera = Camera {
                center: *center,
                extent: *extent,
            };
            if camera.scale().is_some() {
                return camera;
            }
        }
        Camera::default()
    }

    pub fn timeline(&self) -> &Timeline {
        &self.timeline
    }

    pub fn add_step(&mut self, step: Step) {
        self.timeline.steps.push(step);
    }

    pub fn duration(&self) -> f64 {
        self.timeline.duration()
    }
}

fn index_for(
    order: &[ObjectId],
    wanted: Genre,
    genre_of: impl Fn(ObjectId) -> Option<Genre>,
) -> usize {
    for (position, id) in order.iter().enumerate().rev() {
        if genre_of(*id).is_some_and(|other| other <= wanted) {
            return position + 1;
        }
    }
    0
}

fn context(evaluated: &EvaluatedScene) -> EvalContext {
    EvalContext {
        objects: evaluated.values.clone(),
        variables: Vec::new(),
        time: evaluated.time,
    }
}

fn evaluate_object(
    construction: &Construction,
    id: ObjectId,
    started: &[(&Animation, f64)],
    ctx: &mut EvalContext,
) -> Option<ObjectValue> {
    if !started.iter().any(|(animation, _)| animation.object == id) {
        return construction.evaluate(ctx);
    };

    let mut construction = construction.clone();
    for &(animation, weight) in started {
        if animation.object != id {
            continue;
        }
        let expr = construction.property_mut(animation.property)?;
        let current = expr.evaluate(ctx)?;

        *expr = Expr::Constant(current.interpolate(&animation.to, weight)?);
    }

    construction.evaluate(ctx)
}

#[cfg(test)]
mod tests;

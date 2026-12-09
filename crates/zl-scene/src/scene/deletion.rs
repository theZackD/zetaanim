use crate::{Command, CommandError, ObjectId, Scene, Step};
use std::collections::{BTreeMap, BTreeSet};

impl Scene {
    pub fn deletion(&self, roots: &[ObjectId]) -> Result<Command, CommandError> {
        let deleted = self.with_dependents(roots)?;
        let mut commands = Vec::new();
        let mut emptied = Vec::new();
        for (index, step) in self.timeline.steps.iter().enumerate() {
            let mut kept = step.animations.clone();
            kept.retain(|animation| !deleted.contains(&animation.object));
            if kept.len() == step.animations.len() {
                continue;
            }
            if kept.is_empty() {
                emptied.push(index);
            } else {
                let step = Step {
                    animations: kept,
                    pause: step.pause,
                };
                commands.push(Command::ReplaceStep { index, step });
            }
        }
        for index in emptied.into_iter().rev() {
            commands.push(Command::RemoveStep { index });
        }
        if let Some(camera) = self.active_camera
            && deleted.contains(&camera)
        {
            commands.push(Command::SetActiveCamera(None));
        }
        for id in deleted {
            commands.push(Command::RemoveObject { id });
        }
        Ok(Command::Group(commands))
    }

    pub fn with_dependents(&self, roots: &[ObjectId]) -> Result<BTreeSet<ObjectId>, CommandError> {
        let mut dependents: BTreeMap<ObjectId, Vec<ObjectId>> = BTreeMap::new();
        for (id, object) in &self.objects {
            for dependency in object.construction.dependencies() {
                dependents.entry(dependency).or_default().push(*id);
            }
        }
        let mut pending = Vec::new();
        for root in roots {
            if !self.objects.contains_key(root) {
                return Err(CommandError::UnknownObject(*root));
            }
            pending.push(*root);
        }
        let mut deleted = BTreeSet::new();
        while let Some(id) = pending.pop() {
            if deleted.insert(id)
                && let Some(list) = dependents.get(&id)
            {
                pending.extend(list);
            }
        }
        Ok(deleted)
    }
}

#[cfg(test)]
mod tests;

use crate::{Canvas, Command, CommandError, Object, ObjectId, Scene, Step};

impl Scene {
    pub fn apply(&mut self, command: Command) -> Result<Command, CommandError> {
        match command {
            Command::InsertObject { id, object } => self.insert_object(id, object),
            Command::RemoveObject { id } => self.remove_object(id),
            Command::ReplaceObject { id, object } => self.replace_object(id, object),
            Command::SetCanvas(canvas) => Ok(self.replace_canvas(canvas)),
            Command::SetActiveCamera(camera) => Ok(self.replace_active_camera(camera)),
            Command::InsertStep { index, step } => self.insert_step(index, step),
            Command::RemoveStep { index } => self.remove_step(index),
            Command::ReplaceStep { index, step } => self.replace_step(index, step),
            Command::Group(commands) => self.apply_group(commands),
        }
    }

    fn apply_group(&mut self, commands: Vec<Command>) -> Result<Command, CommandError> {
        let mut inverses = Vec::new();
        if let Err(error) = self.apply_all(commands, &mut inverses) {
            self.roll_back(inverses);
            return Err(error);
        }
        inverses.reverse();
        Ok(Command::Group(inverses))
    }

    fn apply_all(
        &mut self,
        commands: Vec<Command>,
        inverses: &mut Vec<Command>,
    ) -> Result<(), CommandError> {
        for command in commands {
            inverses.push(self.apply(command)?);
        }
        Ok(())
    }

    fn roll_back(&mut self, inverses: Vec<Command>) {
        for inverse in inverses.into_iter().rev() {
            self.apply(inverse)
                .expect("the inverse of a command that just applied must apply");
        }
    }

    fn insert_object(
        &mut self,
        id: ObjectId,
        object: Box<Object>,
    ) -> Result<Command, CommandError> {
        if id.0 >= self.next_id {
            return Err(CommandError::IdNotReserved(id));
        }
        if self.objects.contains_key(&id) {
            return Err(CommandError::IdTaken(id));
        }
        self.objects.insert(id, *object);
        Ok(Command::RemoveObject { id })
    }

    fn remove_object(&mut self, id: ObjectId) -> Result<Command, CommandError> {
        match self.objects.remove(&id) {
            Some(object) => Ok(Command::InsertObject {
                id,
                object: Box::new(object),
            }),
            None => Err(CommandError::UnknownObject(id)),
        }
    }

    fn replace_object(
        &mut self,
        id: ObjectId,
        object: Box<Object>,
    ) -> Result<Command, CommandError> {
        match self.objects.get_mut(&id) {
            Some(slot) => {
                let old = std::mem::replace(slot, *object);
                Ok(Command::ReplaceObject {
                    id,
                    object: Box::new(old),
                })
            }
            None => Err(CommandError::UnknownObject(id)),
        }
    }

    fn replace_canvas(&mut self, canvas: Canvas) -> Command {
        let old = std::mem::replace(&mut self.canvas, canvas);
        Command::SetCanvas(old)
    }

    fn replace_active_camera(&mut self, camera: Option<ObjectId>) -> Command {
        let old = std::mem::replace(&mut self.active_camera, camera);
        Command::SetActiveCamera(old)
    }

    fn insert_step(&mut self, index: usize, step: Step) -> Result<Command, CommandError> {
        let steps = &mut self.timeline.steps;
        if index > steps.len() {
            return Err(CommandError::StepOutOfRange(index));
        }
        steps.insert(index, step);
        Ok(Command::RemoveStep { index })
    }

    fn remove_step(&mut self, index: usize) -> Result<Command, CommandError> {
        let steps = &mut self.timeline.steps;
        if index >= steps.len() {
            return Err(CommandError::StepOutOfRange(index));
        }
        let step = steps.remove(index);
        Ok(Command::InsertStep { index, step })
    }

    fn replace_step(&mut self, index: usize, step: Step) -> Result<Command, CommandError> {
        match self.timeline.steps.get_mut(index) {
            Some(slot) => {
                let old = std::mem::replace(slot, step);
                Ok(Command::ReplaceStep { index, step: old })
            }
            None => Err(CommandError::StepOutOfRange(index)),
        }
    }
}

#[cfg(test)]
mod tests;

use crate::{Command, CommandError, ObjectId, Scene};

pub struct History {
    scene: Scene,
    undo: Vec<Command>,
    redo: Vec<Command>,
    revision: u64,
}

impl History {
    pub fn new(scene: Scene) -> Self {
        History {
            scene,
            undo: Vec::new(),
            redo: Vec::new(),
            revision: 0,
        }
    }

    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn reserve_id(&mut self) -> Result<ObjectId, CommandError> {
        self.scene.reserve_id()
    }

    pub fn execute(&mut self, command: Command) -> Result<(), CommandError> {
        let before = self.scene.defects();
        let inverse = self.scene.apply(command)?;
        if let Some(error) = self.scene.defects().new_since(&before) {
            self.scene
                .apply(inverse)
                .expect("the inverse of a command that just applied must apply");
            return Err(error);
        }
        self.undo.push(inverse);
        self.redo.clear();
        self.revision += 1;
        Ok(())
    }

    pub fn undo(&mut self) -> bool {
        let moved = replay(&mut self.scene, &mut self.undo, &mut self.redo);
        if moved {
            self.revision += 1;
        }
        moved
    }

    pub fn redo(&mut self) -> bool {
        let moved = replay(&mut self.scene, &mut self.redo, &mut self.undo);
        if moved {
            self.revision += 1;
        }
        moved
    }
}

fn replay(scene: &mut Scene, from: &mut Vec<Command>, to: &mut Vec<Command>) -> bool {
    let Some(command) = from.pop() else {
        return false;
    };
    let inverse = scene
        .apply(command)
        .expect("undo and redo bring back a state the scene was in");
    to.push(inverse);
    true
}

#[cfg(test)]
mod tests;

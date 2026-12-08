use crate::{Command, CommandError, ObjectId, Scene};

pub struct History {
    scene: Scene,
    undo: Vec<Command>,
    redo: Vec<Command>,
    revision: u64,
    merging: bool,
    saved: Option<usize>,
}

impl History {
    pub fn new(scene: Scene) -> Self {
        History {
            scene,
            undo: Vec::new(),
            redo: Vec::new(),
            revision: 0,
            merging: false,
            saved: Some(0),
        }
    }

    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn is_modified(&self) -> bool {
        self.saved != Some(self.undo.len())
    }

    pub fn mark_saved(&mut self) {
        self.merging = false;
        self.saved = Some(self.undo.len());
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
        self.merging = false;
        let inverse = self.checked_apply(command)?;
        self.drop_redo();
        self.undo.push(inverse);
        self.revision += 1;
        Ok(())
    }

    pub fn execute_merging(&mut self, command: Command) -> Result<(), CommandError> {
        let inverse = self.checked_apply(command)?;
        self.drop_redo();
        let merges = self.merging
            && self
                .undo
                .last()
                .is_some_and(|last| last.same_target(&inverse));
        if !merges {
            self.undo.push(inverse);
            self.merging = true;
        }
        self.revision += 1;
        Ok(())
    }

    pub fn close_merge(&mut self) {
        self.merging = false;
    }

    fn drop_redo(&mut self) {
        self.redo.clear();
        if self.saved.is_some_and(|depth| depth > self.undo.len()) {
            self.saved = None;
        }
    }

    fn checked_apply(&mut self, command: Command) -> Result<Command, CommandError> {
        let before = self.scene.defects();
        let inverse = self.scene.apply(command)?;
        if let Some(error) = self.scene.defects().new_since(&before) {
            self.scene
                .apply(inverse)
                .expect("the inverse of a command that just applied must apply");
            return Err(error);
        }
        Ok(inverse)
    }

    pub fn undo(&mut self) -> bool {
        self.merging = false;
        let moved = replay(&mut self.scene, &mut self.undo, &mut self.redo);
        if moved {
            self.revision += 1;
        }
        moved
    }

    pub fn redo(&mut self) -> bool {
        self.merging = false;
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

use crate::panels::viewport::Viewport;
use crate::playback::Playback;
use zl_scene::{Command, CommandError, History, Scene};

pub struct Document {
    pub history: History,
    pub file_name: Option<String>,
    pub viewport: Viewport,
    pub playback: Playback,
}

impl Document {
    pub fn new(scene: Scene, file_name: Option<String>) -> Self {
        Document {
            history: History::new(scene),
            file_name,
            viewport: Viewport::new(),
            playback: Playback::new(),
        }
    }

    pub fn execute(&mut self, command: Command) -> Result<(), CommandError> {
        self.history.execute(command)?;
        self.keep_time_in_scene();
        Ok(())
    }

    pub fn execute_merging(&mut self, command: Command) -> Result<(), CommandError> {
        self.history.execute_merging(command)?;
        self.keep_time_in_scene();
        Ok(())
    }

    pub fn undo(&mut self) {
        if self.history.undo() {
            self.keep_time_in_scene();
        }
    }

    pub fn redo(&mut self) {
        if self.history.redo() {
            self.keep_time_in_scene();
        }
    }

    fn keep_time_in_scene(&mut self) {
        let duration = self.history.scene().duration();
        self.playback.seek(self.playback.time(), duration);
    }
}

#[cfg(test)]
mod tests;

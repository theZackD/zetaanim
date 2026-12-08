use crate::creation::Endpoint;
use crate::panels::viewport::Viewport;
use crate::playback::Playback;
use std::io;
use std::path::PathBuf;
use zl_scene::{Command, CommandError, History, Scene};

pub struct Document {
    pub history: History,
    pub path: Option<PathBuf>,
    pub viewport: Viewport,
    pub playback: Playback,
    construction: Option<Started>,
}

#[derive(Clone, Copy)]
struct Started {
    first: Endpoint,
    revision: u64,
}

impl Document {
    pub fn new(scene: Scene, path: Option<PathBuf>) -> Self {
        Document {
            history: History::new(scene),
            path,
            viewport: Viewport::new(),
            playback: Playback::new(),
            construction: None,
        }
    }

    pub fn file_name(&self) -> Option<String> {
        let name = self.path.as_ref()?.file_name()?;
        Some(name.to_string_lossy().into_owned())
    }

    pub fn save_to(&mut self, path: PathBuf) -> io::Result<()> {
        self.history.scene().save(&path)?;
        self.path = Some(path);
        self.history.mark_saved();
        Ok(())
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

    pub fn construction(&self) -> Option<Endpoint> {
        self.construction
            .filter(|started| started.revision == self.history.revision())
            .map(|started| started.first)
    }

    pub fn start_construction(&mut self, first: Endpoint) {
        self.construction = Some(Started {
            first,
            revision: self.history.revision(),
        });
    }

    pub fn cancel_construction(&mut self) -> bool {
        let cancelled = self.construction().is_some();
        self.construction = None;
        cancelled
    }

    pub fn can_undo(&self) -> bool {
        self.construction().is_some() || self.history.can_undo()
    }

    pub fn undo(&mut self) {
        if self.cancel_construction() {
            return;
        }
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

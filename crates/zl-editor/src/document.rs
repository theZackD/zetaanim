use crate::creation::Endpoint;
use crate::drag::Drag;
use crate::panels::viewport::Viewport;
use crate::playback::Playback;
use std::collections::BTreeSet;
use std::io;
use std::path::PathBuf;
use zl_scene::{Command, CommandError, DVec2, History, ObjectId, Scene};

pub struct Document {
    pub history: History,
    pub path: Option<PathBuf>,
    pub viewport: Viewport,
    pub playback: Playback,
    construction: Option<Started>,
    selection: BTreeSet<ObjectId>,
    marquee: Option<DVec2>,
    drag: Option<Drag>,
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
            selection: BTreeSet::new(),
            marquee: None,
            drag: None,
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
        self.keep_in_scene();
        Ok(())
    }

    pub fn execute_merging(&mut self, command: Command) -> Result<(), CommandError> {
        self.history.execute_merging(command)?;
        self.keep_in_scene();
        Ok(())
    }

    pub fn selection(&self) -> &BTreeSet<ObjectId> {
        &self.selection
    }

    pub fn select_only(&mut self, id: ObjectId) {
        self.selection.clear();
        self.selection.insert(id);
    }

    pub fn toggle_selected(&mut self, id: ObjectId) {
        if !self.selection.remove(&id) {
            self.selection.insert(id);
        }
    }

    pub fn select_many(&mut self, ids: Vec<ObjectId>, add: bool) {
        if !add {
            self.selection.clear();
        }
        self.selection.extend(ids);
    }

    pub fn start_marquee(&mut self, start: DVec2) {
        self.marquee = Some(start);
    }

    pub fn marquee(&self) -> Option<DVec2> {
        self.marquee
    }

    pub fn take_marquee(&mut self) -> Option<DVec2> {
        self.marquee.take()
    }

    pub fn start_drag(&mut self, drag: Drag) {
        self.drag = Some(drag);
    }

    pub fn drag(&self) -> Option<&Drag> {
        self.drag.as_ref()
    }

    pub fn take_drag(&mut self) -> Option<Drag> {
        self.drag.take()
    }

    pub fn clear_selection(&mut self) -> bool {
        let cleared = !self.selection.is_empty();
        self.selection.clear();
        cleared
    }

    pub fn select_all(&mut self) {
        let scene = self.history.scene();
        let evaluated = scene.evaluate(self.playback.time());
        self.selection = scene.selectable(&evaluated).into_iter().collect();
    }

    pub fn removed_with_selection(&self) -> Result<BTreeSet<ObjectId>, CommandError> {
        let ids: Vec<ObjectId> = self.selection.iter().copied().collect();
        self.history.scene().with_dependents(&ids)
    }

    pub fn delete_selection(&mut self) -> Result<(), CommandError> {
        if self.selection.is_empty() {
            return Ok(());
        }
        let ids: Vec<ObjectId> = self.selection.iter().copied().collect();
        let command = self.history.scene().deletion(&ids)?;
        self.execute(command)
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
            self.keep_in_scene();
        }
    }

    pub fn redo(&mut self) {
        if self.history.redo() {
            self.keep_in_scene();
        }
    }

    fn keep_in_scene(&mut self) {
        let scene = self.history.scene();
        self.playback.seek(self.playback.time(), scene.duration());
        self.selection.retain(|id| scene.get(*id).is_some());
    }
}

#[cfg(test)]
mod tests;

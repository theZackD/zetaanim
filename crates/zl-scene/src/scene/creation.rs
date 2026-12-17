use super::names::{automatic_segment_name, circle_name, first_free, point_name};
use super::{Scene, index_for};
use crate::draw::{Genre, genre};
use crate::{Command, Object, ObjectId};
use std::collections::{BTreeMap, BTreeSet};

pub struct Creation {
    order: Vec<ObjectId>,
    genres: BTreeMap<ObjectId, Genre>,
    taken: BTreeSet<String>,
    commands: Vec<Command>,
}

impl Scene {
    pub fn creation(&self) -> Creation {
        Creation {
            order: self.order.clone(),
            genres: self
                .objects
                .iter()
                .map(|(id, object)| (*id, genre(object)))
                .collect(),
            taken: self
                .objects
                .values()
                .map(|object| object.name.clone())
                .collect(),
            commands: Vec::new(),
        }
    }
}

impl Creation {
    pub fn free_point_name(&self) -> String {
        first_free(&self.taken, point_name)
    }

    pub fn free_segment_name(&self, start: &str, end: &str) -> String {
        first_free(&self.taken, |index| {
            automatic_segment_name(start, end, index)
        })
    }

    pub fn free_circle_name(&self) -> String {
        first_free(&self.taken, circle_name)
    }

    pub fn add(&mut self, id: ObjectId, object: Object) {
        let wanted = genre(&object);
        let index = index_for(&self.order, wanted, |other| {
            self.genres.get(&other).copied()
        });
        self.order.insert(index, id);
        self.genres.insert(id, wanted);
        self.taken.insert(object.name.clone());
        self.commands.push(Command::InsertObject {
            id,
            object: Box::new(object),
            index,
        });
    }

    pub fn finish(self) -> Command {
        Command::Group(self.commands)
    }
}

#[cfg(test)]
mod tests;

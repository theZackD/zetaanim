use super::Scene;
use crate::draw::{Genre, genre};
use crate::{Command, ObjectId};
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reorder {
    Forward,
    Backward,
    Front,
    Back,
}

impl Scene {
    pub fn reorder(&self, ids: &[ObjectId], action: Reorder) -> Option<Command> {
        let selected = self.known(ids);
        let target = match action {
            Reorder::Front => self.gathered(&selected, false),
            Reorder::Back => self.gathered(&selected, true),
            Reorder::Forward => self.forward(&selected),
            Reorder::Backward => self.backward(&selected),
        };
        moves(&self.order, &target)
    }

    pub fn arrange(&self, ids: &[ObjectId]) -> Option<Command> {
        let arranged = self.known(ids);
        if arranged.len() != ids.len() {
            return None;
        }
        let mut target = self.order.clone();
        let slots = target.iter_mut().filter(|id| arranged.contains(id));
        for (slot, id) in slots.zip(ids) {
            *slot = *id;
        }
        moves(&self.order, &target)
    }

    fn known(&self, ids: &[ObjectId]) -> BTreeSet<ObjectId> {
        ids.iter()
            .copied()
            .filter(|id| self.objects.contains_key(id))
            .collect()
    }

    fn gathered(&self, selected: &BTreeSet<ObjectId>, below: bool) -> Vec<ObjectId> {
        let mut moved = Vec::new();
        let mut kept = Vec::new();
        for id in &self.order {
            if selected.contains(id) {
                moved.push(*id);
            } else {
                kept.push(*id);
            }
        }
        if below {
            moved.extend(kept);
            moved
        } else {
            kept.extend(moved);
            kept
        }
    }

    fn forward(&self, selected: &BTreeSet<ObjectId>) -> Vec<ObjectId> {
        let mut order = self.order.clone();
        let mut position = order.len();
        while position > 0 {
            position -= 1;
            let id = order[position];
            if !selected.contains(&id) {
                continue;
            }
            if let Some(above) =
                (position + 1..order.len()).find(|&k| self.passes(order[k], selected))
            {
                order.remove(position);
                order.insert(above, id);
            }
        }
        order
    }

    fn backward(&self, selected: &BTreeSet<ObjectId>) -> Vec<ObjectId> {
        let mut order = self.order.clone();
        for position in 0..order.len() {
            let id = order[position];
            if !selected.contains(&id) {
                continue;
            }
            if let Some(below) = (0..position)
                .rev()
                .find(|&k| self.passes(order[k], selected))
            {
                order.remove(position);
                order.insert(below, id);
            }
        }
        order
    }

    fn passes(&self, id: ObjectId, selected: &BTreeSet<ObjectId>) -> bool {
        !selected.contains(&id)
            && self
                .objects
                .get(&id)
                .is_some_and(|object| genre(object) != Genre::Hidden)
    }
}

fn moves(current: &[ObjectId], target: &[ObjectId]) -> Option<Command> {
    let mut order = current.to_vec();
    let mut commands = Vec::new();
    for (index, id) in target.iter().enumerate() {
        if order[index] == *id {
            continue;
        }
        let Some(from) = order.iter().position(|other| other == id) else {
            continue;
        };
        order.remove(from);
        order.insert(index, *id);
        commands.push(Command::MoveObject { id: *id, index });
    }
    (!commands.is_empty()).then_some(Command::Group(commands))
}

#[cfg(test)]
mod tests;

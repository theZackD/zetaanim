use crate::{Canvas, Object, ObjectId, Step};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    InsertObject {
        id: ObjectId,
        object: Box<Object>,
        index: usize,
    },
    RemoveObject {
        id: ObjectId,
    },
    MoveObject {
        id: ObjectId,
        index: usize,
    },
    ReplaceObject {
        id: ObjectId,
        object: Box<Object>,
    },
    SetCanvas(Canvas),
    SetActiveCamera(Option<ObjectId>),
    InsertStep {
        index: usize,
        step: Step,
    },
    RemoveStep {
        index: usize,
    },
    ReplaceStep {
        index: usize,
        step: Step,
    },
    Group(Vec<Command>),
}

impl Command {
    pub(crate) fn same_target(&self, other: &Command) -> bool {
        self.target()
            .is_some_and(|target| other.target().as_ref() == Some(&target))
    }

    fn target(&self) -> Option<Target> {
        match self {
            Command::SetCanvas(_) => Some(Target::Canvas),
            Command::SetActiveCamera(_) => Some(Target::ActiveCamera),
            Command::ReplaceObject { id, .. } => Some(Target::Object(*id)),
            Command::MoveObject { id, .. } => Some(Target::Order(*id)),
            Command::ReplaceStep { index, .. } => Some(Target::Step(*index)),
            Command::Group(commands) => replaced_objects(commands).map(Target::Objects),
            Command::InsertObject { .. }
            | Command::RemoveObject { .. }
            | Command::InsertStep { .. }
            | Command::RemoveStep { .. } => None,
        }
    }
}

fn replaced_objects(commands: &[Command]) -> Option<BTreeSet<ObjectId>> {
    let mut ids = BTreeSet::new();
    for command in commands {
        match command {
            Command::ReplaceObject { id, .. } => {
                ids.insert(*id);
            }
            Command::InsertObject { .. }
            | Command::RemoveObject { .. }
            | Command::MoveObject { .. }
            | Command::SetCanvas(_)
            | Command::SetActiveCamera(_)
            | Command::InsertStep { .. }
            | Command::RemoveStep { .. }
            | Command::ReplaceStep { .. }
            | Command::Group(_) => return None,
        }
    }
    (!ids.is_empty()).then_some(ids)
}

#[derive(Clone, PartialEq, Eq, Debug)]
enum Target {
    Canvas,
    ActiveCamera,
    Object(ObjectId),
    Order(ObjectId),
    Step(usize),
    Objects(BTreeSet<ObjectId>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandError {
    IdsExhausted,
    IdNotReserved(ObjectId),
    IdTaken(ObjectId),
    UnknownObject(ObjectId),
    StepOutOfRange(usize),
    IndexOutOfRange(usize),
    Cycle(ObjectId),
    OrphanReference(ObjectId),
    TooDeep(ObjectId),
    InvalidName(ObjectId),
    NameTaken(ObjectId),
}

#[cfg(test)]
mod tests;

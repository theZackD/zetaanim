use crate::{Canvas, Object, ObjectId, Step};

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
            .is_some_and(|target| other.target() == Some(target))
    }

    fn target(&self) -> Option<Target> {
        match self {
            Command::SetCanvas(_) => Some(Target::Canvas),
            Command::SetActiveCamera(_) => Some(Target::ActiveCamera),
            Command::ReplaceObject { id, .. } => Some(Target::Object(*id)),
            Command::MoveObject { id, .. } => Some(Target::Order(*id)),
            Command::ReplaceStep { index, .. } => Some(Target::Step(*index)),
            Command::InsertObject { .. }
            | Command::RemoveObject { .. }
            | Command::InsertStep { .. }
            | Command::RemoveStep { .. }
            | Command::Group(_) => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Target {
    Canvas,
    ActiveCamera,
    Object(ObjectId),
    Order(ObjectId),
    Step(usize),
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
}

#[cfg(test)]
mod tests;

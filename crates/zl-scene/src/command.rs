use crate::{Canvas, Object, ObjectId, Step};

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    InsertObject { id: ObjectId, object: Box<Object> },
    RemoveObject { id: ObjectId },
    ReplaceObject { id: ObjectId, object: Box<Object> },
    SetCanvas(Canvas),
    SetActiveCamera(Option<ObjectId>),
    InsertStep { index: usize, step: Step },
    RemoveStep { index: usize },
    ReplaceStep { index: usize, step: Step },
    Group(Vec<Command>),
}

impl Command {
    pub(crate) fn same_target(&self, other: &Command) -> bool {
        match (self, other) {
            (Command::SetCanvas(_), Command::SetCanvas(_)) => true,
            (Command::SetActiveCamera(_), Command::SetActiveCamera(_)) => true,
            (Command::ReplaceObject { id: a, .. }, Command::ReplaceObject { id: b, .. }) => a == b,
            (Command::ReplaceStep { index: a, .. }, Command::ReplaceStep { index: b, .. }) => {
                a == b
            }
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandError {
    IdsExhausted,
    IdNotReserved(ObjectId),
    IdTaken(ObjectId),
    UnknownObject(ObjectId),
    StepOutOfRange(usize),
    Cycle(ObjectId),
    OrphanReference(ObjectId),
    TooDeep(ObjectId),
}

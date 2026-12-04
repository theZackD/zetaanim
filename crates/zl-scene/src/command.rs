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

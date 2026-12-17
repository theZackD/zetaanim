use super::Scene;
use crate::{
    BuiltInFn, Command, Construction, Expr, MathConstant, Object, ObjectId, Property, TIME_NAME,
};
use std::collections::BTreeSet;

const GREEK: [(&str, char); 33] = [
    ("alpha", 'α'),
    ("beta", 'β'),
    ("gamma", 'γ'),
    ("delta", 'δ'),
    ("epsilon", 'ε'),
    ("zeta", 'ζ'),
    ("eta", 'η'),
    ("theta", 'θ'),
    ("iota", 'ι'),
    ("kappa", 'κ'),
    ("lambda", 'λ'),
    ("mu", 'μ'),
    ("nu", 'ν'),
    ("xi", 'ξ'),
    ("pi", 'π'),
    ("rho", 'ρ'),
    ("sigma", 'σ'),
    ("tau", 'τ'),
    ("upsilon", 'υ'),
    ("phi", 'φ'),
    ("chi", 'χ'),
    ("psi", 'ψ'),
    ("omega", 'ω'),
    ("Gamma", 'Γ'),
    ("Delta", 'Δ'),
    ("Theta", 'Θ'),
    ("Lambda", 'Λ'),
    ("Xi", 'Ξ'),
    ("Pi", 'Π'),
    ("Sigma", 'Σ'),
    ("Phi", 'Φ'),
    ("Psi", 'Ψ'),
    ("Omega", 'Ω'),
];

const BOUND_VARIABLES: [&str; 2] = ["x", "t"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NameError {
    Malformed,
    Reserved,
    Taken,
}

#[derive(Clone, PartialEq, Debug)]
pub struct NamePiece {
    pub text: String,
    pub subscript: bool,
}

fn is_reserved(name: &str) -> bool {
    name == TIME_NAME
        || BOUND_VARIABLES.contains(&name)
        || MathConstant::ALL
            .iter()
            .any(|constant| constant.name() == name)
        || BuiltInFn::ALL
            .iter()
            .any(|function| function.name() == name)
        || Property::ALL
            .iter()
            .any(|property| property.function_name() == Some(name))
}

pub(super) fn is_valid_name(name: &str) -> bool {
    pieces(name).is_some() && !is_reserved(name)
}

impl Scene {
    pub fn check_name(&self, id: ObjectId, name: &str) -> Result<(), NameError> {
        if pieces(name).is_none() {
            return Err(NameError::Malformed);
        }
        if is_reserved(name) {
            return Err(NameError::Reserved);
        }
        let taken = self
            .objects
            .iter()
            .any(|(other, object)| *other != id && object.name == name);
        if taken {
            return Err(NameError::Taken);
        }
        Ok(())
    }

    pub fn renaming(&self, id: ObjectId, name: &str) -> Option<Command> {
        let object = self.objects.get(&id)?;
        if object.name == name {
            return None;
        }
        let followers = self.following_segments(id, name);
        let mut taken: BTreeSet<String> = self
            .objects
            .iter()
            .filter(|(other, _)| **other != id && !followers.iter().any(|f| f.id == **other))
            .map(|(_, other)| other.name.clone())
            .collect();
        taken.insert(name.to_string());
        let mut commands = vec![renamed(id, object, name)];
        for follower in followers {
            let wanted = automatic_segment_name(&follower.start, &follower.end, follower.index);
            let new_name = if taken.contains(&wanted) {
                first_free(&taken, |index| {
                    automatic_segment_name(&follower.start, &follower.end, index)
                })
            } else {
                wanted
            };
            taken.insert(new_name.clone());
            let segment = &self.objects[&follower.id];
            if segment.name != new_name {
                commands.push(renamed(follower.id, segment, &new_name));
            }
        }
        if commands.len() == 1 {
            commands.pop()
        } else {
            Some(Command::Group(commands))
        }
    }

    fn following_segments(&self, id: ObjectId, name: &str) -> Vec<Follower> {
        let mut followers = Vec::new();
        for (segment, object) in &self.objects {
            let Construction::Segment { start, end } = &object.construction else {
                continue;
            };
            let (Some(start_id), Some(end_id)) = (endpoint(start), endpoint(end)) else {
                continue;
            };
            if start_id != id && end_id != id {
                continue;
            }
            let current = |point: ObjectId| self.objects.get(&point).map(|o| o.name.clone());
            let (Some(old_start), Some(old_end)) = (current(start_id), current(end_id)) else {
                continue;
            };
            let Some(index) = automatic_index(&object.name, &old_start, &old_end) else {
                continue;
            };
            let new =
                |point: ObjectId, old: String| if point == id { name.to_string() } else { old };
            followers.push(Follower {
                id: *segment,
                start: new(start_id, old_start),
                end: new(end_id, old_end),
                index,
            });
        }
        followers
    }
}

struct Follower {
    id: ObjectId,
    start: String,
    end: String,
    index: usize,
}

fn renamed(id: ObjectId, object: &Object, name: &str) -> Command {
    Command::ReplaceObject {
        id,
        object: Box::new(Object {
            name: name.to_string(),
            ..object.clone()
        }),
    }
}

fn endpoint(expr: &Expr) -> Option<ObjectId> {
    match expr {
        Expr::Reference {
            object,
            property: Property::Position,
        } => Some(*object),
        Expr::Constant(_)
        | Expr::MathConstant(_)
        | Expr::Reference { .. }
        | Expr::Variable(_)
        | Expr::Time
        | Expr::Unary { .. }
        | Expr::Binary { .. }
        | Expr::Call { .. }
        | Expr::Vector { .. } => None,
    }
}

fn automatic_index(name: &str, start: &str, end: &str) -> Option<usize> {
    let digits = &name[name.trim_end_matches(|c: char| c.is_ascii_digit()).len()..];
    let index = digits
        .parse::<usize>()
        .map_or(0, |number| number.saturating_sub(1));
    (automatic_segment_name(start, end, index) == name).then_some(index)
}

pub fn typed_name(text: &str) -> String {
    text.trim()
        .chars()
        .map(|c| {
            GREEK
                .iter()
                .find(|(_, letter)| *letter == c)
                .map_or(c.to_string(), |(word, _)| word.to_string())
        })
        .collect()
}

pub fn name_pieces(name: &str) -> Vec<NamePiece> {
    pieces(name).unwrap_or_else(|| vec![normal(name.to_string())])
}

fn pieces(name: &str) -> Option<Vec<NamePiece>> {
    match name.strip_prefix('[') {
        Some(inside) => {
            let (points, number) = inside.split_once(']')?;
            if !number.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            let (first, second) = two_points(points)?;
            let mut pieces = vec![normal("[".to_string())];
            for piece in first.into_iter().chain(second) {
                push(&mut pieces, piece);
            }
            push(&mut pieces, normal(format!("]{number}")));
            Some(pieces)
        }
        None => {
            let rest = name.trim_start_matches(|c: char| c.is_ascii_alphabetic());
            let word = &name[..name.len() - rest.len()];
            if word.is_empty() {
                return None;
            }
            ending(word, rest)
        }
    }
}

fn two_points(points: &str) -> Option<(Vec<NamePiece>, Vec<NamePiece>)> {
    (1..points.len()).find_map(|middle| {
        let (first, second) = points.split_at_checked(middle)?;
        Some((point(first)?, point(second)?))
    })
}

fn point(text: &str) -> Option<Vec<NamePiece>> {
    let letter = text
        .chars()
        .next()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|_| 1);
    let greek = GREEK
        .iter()
        .filter(|(word, _)| text.starts_with(word))
        .map(|(word, _)| word.len());
    letter
        .into_iter()
        .chain(greek)
        .find_map(|length| ending(&text[..length], &text[length..]))
}

fn ending(word: &str, text: &str) -> Option<Vec<NamePiece>> {
    let rest = text.trim_start_matches(|c: char| c.is_ascii_digit());
    let digits = &text[..text.len() - rest.len()];
    let after = rest.trim_start_matches('\'');
    let primes = rest.len() - after.len();
    let mut pieces = vec![normal(format!(
        "{}{digits}{}",
        symbol(word),
        prime_marks(primes)
    ))];
    match after.strip_prefix('_') {
        Some(subscript) => {
            if subscript.is_empty() || !subscript.chars().all(|c| c.is_ascii_alphanumeric()) {
                return None;
            }
            pieces.push(NamePiece {
                text: symbol(subscript),
                subscript: true,
            });
        }
        None => {
            if !after.is_empty() {
                return None;
            }
        }
    }
    Some(pieces)
}

fn symbol(word: &str) -> String {
    GREEK
        .iter()
        .find(|(name, _)| *name == word)
        .map_or(word.to_string(), |(_, letter)| letter.to_string())
}

fn prime_marks(primes: usize) -> String {
    let single = if primes % 2 == 1 { "′" } else { "" };
    format!("{}{single}", "″".repeat(primes / 2))
}

fn normal(text: String) -> NamePiece {
    NamePiece {
        text,
        subscript: false,
    }
}

fn push(pieces: &mut Vec<NamePiece>, piece: NamePiece) {
    match pieces.last_mut() {
        Some(last) if last.subscript == piece.subscript => last.text.push_str(&piece.text),
        Some(_) | None => pieces.push(piece),
    }
}

pub(super) fn first_free(taken: &BTreeSet<String>, name: impl Fn(usize) -> String) -> String {
    let mut index = 0;
    loop {
        let candidate = name(index);
        if !taken.contains(&candidate) {
            break candidate;
        }
        index += 1;
    }
}

pub(super) fn point_name(index: usize) -> String {
    let letter = char::from(b'A' + (index % 26) as u8);
    let round = index / 26;
    if round == 0 {
        letter.to_string()
    } else {
        format!("{letter}_{round}")
    }
}

pub(super) fn segment_name(start: &str, end: &str, index: usize) -> String {
    if index == 0 {
        format!("[{start}{end}]")
    } else {
        format!("[{start}{end}]{}", index + 1)
    }
}

pub(super) fn automatic_segment_name(start: &str, end: &str, index: usize) -> String {
    if is_valid_name(&segment_name(start, end, 0)) {
        segment_name(start, end, index)
    } else {
        plain_segment_name(index)
    }
}

pub(super) fn circle_name(index: usize) -> String {
    format!("c{}", index + 1)
}

pub(super) fn plain_segment_name(index: usize) -> String {
    format!("s{}", index + 1)
}

#[cfg(test)]
mod tests;

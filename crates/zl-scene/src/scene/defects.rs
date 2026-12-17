use super::file::MAX_EXPR_DEPTH;
use super::names::is_valid_name;
use crate::{CommandError, ObjectId, Scene};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Holder {
    Object(ObjectId),
    Timeline,
    Camera,
}

pub(crate) struct Defects {
    cycles: BTreeSet<ObjectId>,
    orphans: BTreeSet<(Holder, ObjectId)>,
    too_deep: BTreeSet<ObjectId>,
    invalid_names: BTreeSet<(ObjectId, String)>,
    shared_names: BTreeSet<(ObjectId, String)>,
}

impl Defects {
    pub(crate) fn new_since(&self, before: &Defects) -> Option<CommandError> {
        if let Some(id) = self.cycles.difference(&before.cycles).next() {
            return Some(CommandError::Cycle(*id));
        }
        if let Some((_, id)) = self.orphans.difference(&before.orphans).next() {
            return Some(CommandError::OrphanReference(*id));
        }
        if let Some(id) = self.too_deep.difference(&before.too_deep).next() {
            return Some(CommandError::TooDeep(*id));
        }
        if let Some((id, _)) = self.invalid_names.difference(&before.invalid_names).next() {
            return Some(CommandError::InvalidName(*id));
        }
        if let Some((id, _)) = self.shared_names.difference(&before.shared_names).next() {
            return Some(CommandError::NameTaken(*id));
        }
        None
    }
}

impl Scene {
    pub(crate) fn defects(&self) -> Defects {
        Defects {
            cycles: self.cycle_members(),
            orphans: self.orphan_references(),
            too_deep: self.too_deep_objects(),
            invalid_names: self.invalid_names(),
            shared_names: self.shared_names(),
        }
    }

    fn invalid_names(&self) -> BTreeSet<(ObjectId, String)> {
        self.objects
            .iter()
            .filter(|(_, object)| !is_valid_name(&object.name))
            .map(|(id, object)| (*id, object.name.clone()))
            .collect()
    }

    fn shared_names(&self) -> BTreeSet<(ObjectId, String)> {
        let mut owners: BTreeMap<&str, Vec<ObjectId>> = BTreeMap::new();
        for (id, object) in &self.objects {
            owners.entry(&object.name).or_default().push(*id);
        }
        owners
            .into_iter()
            .filter(|(_, ids)| ids.len() > 1)
            .flat_map(|(name, ids)| ids.into_iter().map(move |id| (id, name.to_string())))
            .collect()
    }

    fn cycle_members(&self) -> BTreeSet<ObjectId> {
        let (_, blocked) = self.evaluation_order();
        let mut edges: BTreeMap<ObjectId, Vec<ObjectId>> = BTreeMap::new();
        for id in &blocked {
            let mut targets = Vec::new();
            if let Some(object) = self.objects.get(id) {
                for dependency in object.construction.dependencies() {
                    if blocked.contains(&dependency) {
                        targets.push(dependency);
                    }
                }
            }
            edges.insert(*id, targets);
        }
        let mut tarjan = Tarjan {
            edges: &edges,
            order: BTreeMap::new(),
            low: BTreeMap::new(),
            stack: Vec::new(),
            on_stack: BTreeSet::new(),
            members: BTreeSet::new(),
        };
        for root in edges.keys() {
            if !tarjan.order.contains_key(root) {
                tarjan.run_from(*root);
            }
        }
        tarjan.members
    }

    fn orphan_references(&self) -> BTreeSet<(Holder, ObjectId)> {
        let mut orphans = BTreeSet::new();
        for (id, object) in &self.objects {
            for dependency in object.construction.dependencies() {
                if !self.objects.contains_key(&dependency) {
                    orphans.insert((Holder::Object(*id), dependency));
                }
            }
        }
        for step in &self.timeline.steps {
            for animation in &step.animations {
                if !self.objects.contains_key(&animation.object) {
                    orphans.insert((Holder::Timeline, animation.object));
                }
            }
        }
        if let Some(camera) = self.active_camera
            && !self.objects.contains_key(&camera)
        {
            orphans.insert((Holder::Camera, camera));
        }
        orphans
    }

    fn too_deep_objects(&self) -> BTreeSet<ObjectId> {
        let mut too_deep = BTreeSet::new();
        for (id, object) in &self.objects {
            if object.construction.depth() > MAX_EXPR_DEPTH {
                too_deep.insert(*id);
            }
        }
        too_deep
    }
}

struct Tarjan<'a> {
    edges: &'a BTreeMap<ObjectId, Vec<ObjectId>>,
    order: BTreeMap<ObjectId, usize>,
    low: BTreeMap<ObjectId, usize>,
    stack: Vec<ObjectId>,
    on_stack: BTreeSet<ObjectId>,
    members: BTreeSet<ObjectId>,
}

impl Tarjan<'_> {
    fn run_from(&mut self, root: ObjectId) {
        self.discover(root);
        let mut calls = vec![(root, 0)];
        while let Some((node, next)) = calls.pop() {
            match self.edges[&node].get(next).copied() {
                Some(target) => {
                    calls.push((node, next + 1));
                    if !self.order.contains_key(&target) {
                        self.discover(target);
                        calls.push((target, 0));
                    } else if self.on_stack.contains(&target) {
                        self.lower(node, self.order[&target]);
                    }
                }
                None => {
                    if let Some(&(parent, _)) = calls.last() {
                        self.lower(parent, self.low[&node]);
                    }
                    if self.low[&node] == self.order[&node] {
                        self.close_component(node);
                    }
                }
            }
        }
    }

    fn discover(&mut self, node: ObjectId) {
        let rank = self.order.len();
        self.order.insert(node, rank);
        self.low.insert(node, rank);
        self.stack.push(node);
        self.on_stack.insert(node);
    }

    fn lower(&mut self, node: ObjectId, rank: usize) {
        if rank < self.low[&node] {
            self.low.insert(node, rank);
        }
    }

    fn close_component(&mut self, root: ObjectId) {
        let mut component = Vec::new();
        while let Some(member) = self.stack.pop() {
            self.on_stack.remove(&member);
            component.push(member);
            if member == root {
                break;
            }
        }
        let refers_to_itself = self.edges[&root].contains(&root);
        if component.len() > 1 || refers_to_itself {
            self.members.extend(component);
        }
    }
}

#[cfg(test)]
mod tests;

//! The locals of a body that keep addressed references (`Addressed`): which may hold one made of
//! no place a back end names, followed through the locals each is given to, to where the place is
//! read or the reference is handed on, where a pointer made is refused as one of an unnamed place.

use std::collections::{BTreeMap, BTreeSet};

use crate::symbol::{LocalId, SpanId};
use crate::types::Type;

/// Where an addressed reference is kept.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Keeping {
    /// In a local of the body.
    Local(LocalId),
    /// Handed to a function, or out of the body.
    Elsewhere,
}

/// What a body keeps addressed references in.
#[derive(Default, Debug)]
pub struct KeptReferences {
    /// The locals that hold one.
    held: BTreeSet<LocalId>,
    /// Those that may hold one of no address.
    unplaced: BTreeSet<LocalId>,
    /// The locals each is given the reference of.
    copied_to: BTreeMap<LocalId, Vec<LocalId>>,
    /// Where each local's place is read or it is handed on, with what it points at.
    uses: BTreeMap<LocalId, Vec<(Type, SpanId)>>,
}

impl KeptReferences {
    /// `local` holds an addressed reference.
    pub fn hold(&mut self, local: LocalId) {
        self.held.insert(local);
    }

    /// Whether `local` holds an addressed reference.
    pub fn holds(&self, local: LocalId) -> bool {
        self.held.contains(&local)
    }

    /// `to` is given the reference `from` holds: the uses refused if `from` may hold one of no
    /// address.
    pub fn copied(&mut self, from: LocalId, to: LocalId) -> Vec<(Type, SpanId)> {
        self.copied_to.entry(from).or_default().push(to);
        if self.unplaced.contains(&from) {
            self.unplaced_in(to)
        } else {
            Vec::new()
        }
    }

    /// The place `local` refers to is read, or `local` is handed on, at `span`: whether that is
    /// refused, as `local` may hold a reference of no address.
    pub fn used(&mut self, local: LocalId, pointee: &Type, span: SpanId) -> bool {
        self.uses
            .entry(local)
            .or_default()
            .push((pointee.clone(), span));
        self.unplaced.contains(&local)
    }

    /// `local` may hold a reference of no address: each use of it, and of each local given it,
    /// that is refused.
    pub fn unplaced_in(&mut self, local: LocalId) -> Vec<(Type, SpanId)> {
        let mut pending = vec![local];
        let mut refused = Vec::new();
        while let Some(local) = pending.pop() {
            if !self.unplaced.insert(local) {
                continue;
            }
            refused.extend(self.uses.get(&local).cloned().unwrap_or_default());
            pending.extend(self.copied_to.get(&local).cloned().unwrap_or_default());
        }
        refused
    }
}

#[cfg(test)]
mod tests {
    use super::KeptReferences;
    use crate::symbol::{CrateKey, LocalId, SpanId};
    use crate::types::Type;

    #[test]
    fn a_reference_of_no_address_is_refused_wherever_it_reaches() {
        let span = SpanId {
            krate: CrateKey(0),
            index: 0,
        };
        let mut kept = KeptReferences::default();
        let (first, second) = (LocalId(0), LocalId(1));
        assert!(kept.copied(first, second).is_empty());
        assert!(!kept.used(second, &Type::Bool, span));
        assert_eq!(kept.unplaced_in(first), vec![(Type::Bool, span)]);
        assert!(kept.used(second, &Type::Bool, span));
        assert!(kept.unplaced_in(second).is_empty());
    }
}

//! The locals of a body that keep addressed references (`Addressed`): which may hold one made of
//! no place a back end names, followed through the locals each is given to, to where the place is
//! read or the reference is handed on, where a pointer made is refused as one of an unnamed place.

use std::collections::{BTreeMap, BTreeSet};

use super::parameters::Use;
use crate::symbol::LocalId;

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
    /// Where each local's place is read or it is handed on.
    uses: BTreeMap<LocalId, Vec<Use>>,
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
    pub fn copied(&mut self, from: LocalId, to: LocalId) -> Vec<Use> {
        self.copied_to.entry(from).or_default().push(to);
        if self.unplaced.contains(&from) {
            self.unplaced_in(to)
        } else {
            Vec::new()
        }
    }

    /// The place `local` refers to is read, or `local` is handed on, as `used` says: whether that
    /// is refused, as `local` may hold a reference of no address.
    pub fn used(&mut self, local: LocalId, used: Use) -> bool {
        self.uses.entry(local).or_default().push(used);
        self.unplaced.contains(&local)
    }

    /// Each use of the reference `local` holds: its own, and those of each local given it.
    pub fn uses_from(&self, local: LocalId) -> Vec<Use> {
        let mut pending = vec![local];
        let mut seen = BTreeSet::new();
        let mut found = Vec::new();
        while let Some(local) = pending.pop() {
            if !seen.insert(local) {
                continue;
            }
            found.extend(self.uses.get(&local).cloned().unwrap_or_default());
            pending.extend(self.copied_to.get(&local).cloned().unwrap_or_default());
        }
        found
    }

    /// `local` may hold a reference of no address: each use of it, and of each local given it,
    /// that is refused.
    pub fn unplaced_in(&mut self, local: LocalId) -> Vec<Use> {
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
    use super::super::parameters::Use;
    use super::KeptReferences;
    use crate::symbol::{CrateKey, LocalId, SpanId};
    use crate::types::Type;

    fn read() -> Use {
        Use {
            pointee: Type::Bool,
            span: SpanId {
                krate: CrateKey(0),
                index: 0,
            },
            to: None,
        }
    }

    #[test]
    fn a_reference_of_no_address_is_refused_wherever_it_reaches() {
        let mut kept = KeptReferences::default();
        let (first, second) = (LocalId(0), LocalId(1));
        assert!(kept.copied(first, second).is_empty());
        assert!(!kept.used(second, read()));
        assert_eq!(kept.unplaced_in(first), vec![read()]);
        assert!(kept.used(second, read()));
        assert!(kept.unplaced_in(second).is_empty());
    }

    #[test]
    fn the_uses_of_a_reference_are_those_of_each_local_given_it() {
        let mut kept = KeptReferences::default();
        let (first, second) = (LocalId(0), LocalId(1));
        kept.used(second, read());
        assert!(kept.copied(first, second).is_empty());
        assert_eq!(kept.uses_from(first), vec![read()]);
        assert!(kept.uses_from(second).len() == 1);
    }
}

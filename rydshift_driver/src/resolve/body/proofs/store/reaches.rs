//! What reaches each proof made: the items that asked for it, and the proofs being made that held
//! it, so a failure met in one proof is charged to every item that reaches it through the others.

use std::hash::Hash;

use rustc_data_structures::fx::FxHashSet;

/// What reaches a proof made, by the number it was made as.
struct Made<Owner> {
    askers: Vec<Owner>,
    holders: Vec<usize>,
}

/// The proofs made, in the order they were begun, and which of them are being made.
pub(super) struct Reaches<Owner> {
    made: Vec<Made<Owner>>,
    /// The proofs being made, innermost last.
    making: Vec<usize>,
}

impl<Owner> Default for Reaches<Owner> {
    fn default() -> Self {
        Self {
            made: Vec::new(),
            making: Vec::new(),
        }
    }
}

impl<Owner: Copy + Eq + Hash> Reaches<Owner> {
    /// Records that the proof being made, or `owner` where none is, reaches the proof `made`.
    pub(super) fn reached(&mut self, made: usize, owner: Owner) {
        let holder = self.making.last().copied();
        let Some(entry) = self.made.get_mut(made) else {
            return;
        };
        match holder {
            Some(holder) if entry.holders.last() != Some(&holder) => entry.holders.push(holder),
            None if entry.askers.last() != Some(&owner) => entry.askers.push(owner),
            Some(_) | None => {}
        }
    }

    /// Begins making a proof `owner` asks for, or the proof being made does, and gives the
    /// number it is made as.
    pub(super) fn begin(&mut self, owner: Owner) -> usize {
        let made = self.made.len();
        self.made.push(Made {
            askers: Vec::new(),
            holders: Vec::new(),
        });
        self.reached(made, owner);
        self.making.push(made);
        made
    }

    /// Ends making the innermost proof being made.
    pub(super) fn end(&mut self) {
        self.making.pop();
    }

    /// The proof being made.
    pub(super) fn being_made(&self) -> Option<usize> {
        self.making.last().copied()
    }

    /// Every item that reaches the proof made as `made`, through the proofs that hold it, each
    /// once, in the order the walk meets them.
    pub(super) fn items_reaching(&self, made: usize) -> Vec<Owner> {
        let mut met = FxHashSet::default();
        let mut pending = vec![made];
        let mut owners = Vec::new();
        let mut charged = FxHashSet::default();
        while let Some(current) = pending.pop() {
            if !met.insert(current) {
                continue;
            }
            let Some(entry) = self.made.get(current) else {
                continue;
            };
            owners.extend(
                entry
                    .askers
                    .iter()
                    .copied()
                    .filter(|owner| charged.insert(*owner)),
            );
            pending.extend(entry.holders.iter().copied());
        }
        owners
    }
}

#[cfg(test)]
mod tests {
    use super::Reaches;

    fn sorted(mut owners: Vec<u32>) -> Vec<u32> {
        owners.sort_unstable();
        owners
    }

    #[test]
    fn a_proof_asked_for_again_is_reached_by_each_item_that_asks() {
        let mut reaches = Reaches::default();
        let shared = reaches.begin(1);
        reaches.end();
        reaches.reached(shared, 2);
        reaches.reached(shared, 2);
        reaches.reached(shared, 3);
        assert_eq!(sorted(reaches.items_reaching(shared)), vec![1, 2, 3]);
    }

    #[test]
    fn a_proof_held_by_others_is_reached_by_the_items_that_reach_them() {
        let mut reaches = Reaches::default();
        // Item 1's proof holds an inner one, which item 2's proof holds again once kept.
        let outer = reaches.begin(1);
        let inner = reaches.begin(1);
        reaches.end();
        reaches.end();
        let other = reaches.begin(2);
        reaches.reached(inner, 2);
        reaches.end();
        reaches.reached(other, 3);
        assert_eq!(sorted(reaches.items_reaching(inner)), vec![1, 2, 3]);
        assert_eq!(reaches.items_reaching(outer), vec![1]);
        assert_eq!(sorted(reaches.items_reaching(other)), vec![2, 3]);
    }

    #[test]
    fn a_proof_being_made_holds_what_it_asks_for_and_no_item_does() {
        let mut reaches = Reaches::default();
        let outer = reaches.begin(4);
        assert_eq!(reaches.being_made(), Some(outer));
        let inner = reaches.begin(4);
        assert_eq!(reaches.being_made(), Some(inner));
        reaches.end();
        reaches.end();
        assert_eq!(reaches.being_made(), None);
        // The inner proof was asked for by the outer one, not by item 4 directly.
        assert_eq!(reaches.items_reaching(inner), vec![4]);
    }

    #[test]
    fn a_cycle_of_holders_ends_and_charges_each_item_once() {
        let mut reaches = Reaches::default();
        let first = reaches.begin(5);
        let second = reaches.begin(5);
        reaches.reached(first, 5);
        reaches.end();
        reaches.end();
        reaches.reached(second, 6);
        assert_eq!(sorted(reaches.items_reaching(first)), vec![5, 6]);
        assert_eq!(sorted(reaches.items_reaching(second)), vec![5, 6]);
    }

    #[test]
    fn a_number_never_made_is_reached_by_nothing() {
        let mut reaches: Reaches<u32> = Reaches::default();
        reaches.reached(7, 1);
        assert_eq!(reaches.items_reaching(7), Vec::<u32>::new());
    }
}

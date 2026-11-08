//! Cleanup shared by operands and temporary frames.

use super::Held;
use crate::body::Lowering;
use crate::swift::Statement;

impl Lowering<'_, '_> {
    /// Drops of held values at the current local-scope depth, inner frames and newest values first.
    pub(in crate::body) fn current_held_drops(&mut self) -> Option<Vec<Vec<Statement>>> {
        let held: Vec<Held> = self
            .temporaries
            .iter()
            .rev()
            .filter(|frame| frame.depth == self.drops.len())
            .flat_map(|frame| frame.held.iter().rev().cloned())
            .collect();
        held.iter().map(|held| self.held_drop(held)).collect()
    }
}

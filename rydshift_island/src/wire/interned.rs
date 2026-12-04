//! Text that lives for the rest of the run: a `&'static str` read from the program is kept once
//! for each text it holds, and every later read of the same text borrows the one kept.

use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};

use super::forget::Forget;
use super::{Decode, Input, Malformed};

/// Each text read as a `&'static str`, kept for the rest of the run.
static INTERNED: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());

/// The text, kept for the rest of the run, which `'static` promises. A text read again borrows
/// what was kept the first time, so what is kept grows with the texts read, not the reads.
impl Decode for &'static str {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let length = input.length()?;
        let text = std::str::from_utf8(input.take(length)?).map_err(|_| Malformed::Text)?;
        // A set changed only by whole insertions is whole even where a holder panicked.
        let mut interned = INTERNED.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(kept) = interned.get(text) {
            return Ok(kept);
        }
        let kept: &'static str = Box::leak(Box::from(text));
        interned.insert(kept);
        Ok(kept)
    }
}

/// What was kept stays kept: it is borrowed for the rest of the run.
impl Forget for &'static str {
    fn forget(self) {}
}

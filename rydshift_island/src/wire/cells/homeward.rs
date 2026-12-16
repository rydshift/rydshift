//! Cells that go home together keep their addresses until the last of them has: what one holds
//! may refer to another, which it writes by its number.

use crate::__rydshift_extern_core::any::TypeId;
use crate::__rydshift_extern_std::cell::RefCell;
use crate::__rydshift_extern_std::{thread_local, vec::Vec};

use super::with_cells;

/// The address of a cell that went home, by which its number is found.
type Address = ((usize, TypeId), u64);

thread_local! {
    /// The addresses of the cells that went home since the outermost batch began, while one runs.
    static BATCH: RefCell<Option<Vec<Address>>> = const { RefCell::new(None) };
}

/// Sends cells home with `body`, forgetting their addresses as the last of them has gone.
pub fn together<Answer>(body: impl FnOnce() -> Answer) -> Answer {
    /// Forgets the addresses of the batch as it ends, however it ends.
    struct Ended(bool);
    impl Drop for Ended {
        fn drop(&mut self) {
            if !self.0 {
                return;
            }
            // A thread whose values are dropped has no batch left to end.
            let gone = BATCH
                .try_with(|batch| batch.borrow_mut().take())
                .ok()
                .flatten()
                .unwrap_or_default();
            with_cells(|cells| {
                for (key, number) in gone {
                    // Another cell may be numbered by the address since.
                    if cells.numbers.get(&key) == Some(&number) {
                        cells.numbers.remove(&key);
                    }
                }
            });
        }
    }
    // A value the thread drops as it ends sends its cells home one by one, as no batch is left.
    let outermost = BATCH
        .try_with(|batch| {
            let mut batch = batch.borrow_mut();
            let outermost = batch.is_none();
            if outermost {
                *batch = Some(Vec::new());
            }
            outermost
        })
        .unwrap_or(false);
    let _ended = Ended(outermost);
    body()
}

/// Whether the address `key` of cell `number`, which went home, is forgotten as its batch ends:
/// it is not where no batch runs, as none does on a thread whose values are dropped.
pub(super) fn deferred(key: (usize, TypeId), number: u64) -> bool {
    BATCH
        .try_with(|batch| match batch.borrow_mut().as_mut() {
            Some(gone) => {
                gone.push((key, number));
                true
            }
            None => false,
        })
        .unwrap_or(false)
}

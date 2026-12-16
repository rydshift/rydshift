//! A holder lets go of what it holds once the cells of every holder of its call went home: a cell
//! may hold a borrow of what another parameter lent.

use super::super::cells;
use super::Held;

/// Sends home the cells of each holder of a call as it drops, which it does before the holders,
/// declared before it: together, as a cell may refer to one another parameter lent.
pub struct Homes<'held, const COUNT: usize>(pub [&'held Held; COUNT]);

impl<const COUNT: usize> Drop for Homes<'_, COUNT> {
    fn drop(&mut self) {
        cells::homeward::together(|| {
            for held in self.0 {
                let numbers = held.cells.take();
                if !numbers.is_empty() {
                    held.sent.replace(Some(cells::send_home(numbers)));
                }
            }
        });
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let places = self.places.take();
        // What borrows goes before what it borrows, which was read first.
        let body = move || {
            for place in places.into_iter().rev() {
                // SAFETY: the box is one `place` let go of, which nothing else lets go of.
                unsafe { (place.forget)(place.at) };
            }
        };
        match self.sent.take() {
            Some(sent) => sent.leave(body),
            None => cells::over(self.cells.take(), body),
        }
    }
}

//@ backend: typescript
// What `RefCell::try_borrow` gives while the cell is borrowed mutably has no TypeScript form yet.

use std::cell::{BorrowError, RefCell};

pub fn first(cell: &RefCell<u8>) -> Result<u8, BorrowError> { //~ ERROR rydshift: the TypeScript back end does not translate the errors of `RefCell::try_borrow` and `try_borrow_mut`
    cell.try_borrow().map(|value| *value)
}

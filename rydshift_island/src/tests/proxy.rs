//! The entries of slots' implementations island values keep, with the host's imports standing in
//! as the program's host would answer them.

use std::cell::RefCell;
use std::{thread_local, vec, vec::Vec};

use crate::wire::proxy::{Called, let_go, retain};

thread_local! {
    /// What the host was asked, in order: `true` to retain an entry, `false` to release it.
    static ASKED: RefCell<Vec<(u64, bool)>> = const { RefCell::new(Vec::new()) };
}

#[unsafe(no_mangle)]
extern "C" fn rydshift_proxy_retain(types: u64) {
    ASKED.with_borrow_mut(|asked| asked.push((types, true)));
}

#[unsafe(no_mangle)]
extern "C" fn rydshift_proxy_release(entry: u64, _panicked: *mut u64) -> u64 {
    ASKED.with_borrow_mut(|asked| asked.push((entry, false)));
    0
}

/// Nothing is kept of a release that answers no bytes.
#[unsafe(no_mangle)]
extern "C" fn rydshift_proxy_answer(_into: *mut u8) {}

#[test]
fn the_host_keeps_an_entry_from_the_first_value_that_keeps_it_to_the_last() -> Result<(), Called> {
    retain(7);
    retain(7);
    retain(9);
    assert_eq!(ASKED.with_borrow(Clone::clone), vec![(7, true), (9, true)]);
    let_go(7)?;
    assert_eq!(ASKED.with_borrow(Clone::clone), vec![(7, true), (9, true)]);
    let_go(9)?;
    let_go(7)?;
    assert_eq!(
        ASKED.with_borrow(Clone::clone),
        vec![(7, true), (9, true), (9, false), (7, false)]
    );
    // Kept again after the last let go, the host is asked again.
    retain(7);
    assert_eq!(ASKED.with_borrow(Vec::len), 5);
    Ok(())
}

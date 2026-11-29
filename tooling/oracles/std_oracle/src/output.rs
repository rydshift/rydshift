//! The text an export answers with, and the text it reads, each in a buffer the host reaches
//! through a pointer.

use std::cell::RefCell;
use std::fmt::Debug;

thread_local! {
    static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Where the last answer was written.
#[unsafe(no_mangle)]
pub extern "C" fn kernel_output() -> *const u8 {
    OUTPUT.with_borrow(|output| output.as_ptr())
}

/// Where the host writes the `length` bytes the next export reads.
#[unsafe(no_mangle)]
pub extern "C" fn kernel_input(length: u32) -> *mut u8 {
    INPUT.with_borrow_mut(|input| {
        input.clear();
        input.resize(usize::try_from(length).unwrap_or(0), 0);
        input.as_mut_ptr()
    })
}

/// The text the host wrote. Bytes that are not UTF-8 are a mistake of the host's.
pub fn input() -> String {
    INPUT.with_borrow(|input| String::from_utf8_lossy(input).into_owned())
}

/// Answers with `text`: its length, and the text in the output buffer.
pub fn answer(text: String) -> u32 {
    let length = u32::try_from(text.len()).unwrap_or(u32::MAX);
    OUTPUT.with_borrow_mut(|output| *output = text.into_bytes());
    length
}

/// Answers with what `Debug` writes of `value`.
pub fn debug(value: impl Debug) -> u32 {
    answer(format!("{value:?}"))
}

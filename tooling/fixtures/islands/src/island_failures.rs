//! A generic island function that hands the program's method a value that borrows, as serde's
//! `Error::invalid_type` is handed an `Unexpected`: the method of the program's own, called with
//! what the island found, reads the text it borrows.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &raw const value;
        // SAFETY: the pointer is to a local that is alive.
        let _ = unsafe { pointer.read() };
    };
}

/// What was found where something else was expected, borrowing the text it names, as serde's
/// `Unexpected` does.
#[derive(Debug)]
pub enum Found<'text> {
    Word(&'text str),
    Number(u32),
}

/// A failure of the program's, made from a message or from what was found.
pub trait Failure: Sized {
    fn said(message: String) -> Self;
    fn found(found: Found<'_>) -> Self {
        Self::said(format!("{found:?}"))
    }
}

#[derive(Debug)]
pub struct Complaint(String);

impl Failure for Complaint {
    fn said(message: String) -> Self {
        Complaint(message)
    }

    /// The program's own, which the island hands what it found and borrows.
    fn found(found: Found<'_>) -> Self {
        Complaint(format!("found {found:?}"))
    }
}

/// A failure made of `word`, which the island reads as a number where it can.
fn complained<Failed: Failure>(word: &str) -> Failed {
    set_aside!();
    match word.parse() {
        Ok(number) => Failed::found(Found::Number(number)),
        Err(_) => Failed::found(Found::Word(word)),
    }
}

pub fn main() {
    println!("{}", complained::<Complaint>("twelve").0);
    println!("{}", complained::<Complaint>("12").0);
}

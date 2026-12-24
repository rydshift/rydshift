//! Boxes a crate makes, holds, opens and changes without reading where one lies, which the crates
//! that link it do.

/// A box of a number in a struct of the crate's, let go of by the glue of the crate that drops it.
#[derive(Debug, Clone)]
pub struct Shelf {
    pub number: Box<u64>,
    pub label: Box<Option<String>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tag(pub u8);

pub fn shelf(number: u64) -> Shelf {
    Shelf {
        number: Box::new(number),
        label: Box::new(Some(format!("shelf {number}"))),
    }
}

pub fn number(value: u64) -> Box<u64> {
    Box::new(value)
}

/// Hands the box on as it is.
pub fn passed(boxed: Box<u64>) -> Box<u64> {
    boxed
}

pub fn opened(boxed: Box<u64>) -> u64 {
    *boxed
}

pub fn raised(boxed: &mut Box<u64>) {
    **boxed = boxed.wrapping_add(1);
}

pub fn made<Held>(held: Held) -> Box<Held> {
    Box::new(held)
}

pub fn emptied<Held>(boxed: Box<Held>) -> Held {
    *boxed
}

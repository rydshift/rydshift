//! A dependency that owns a type whose raw pointer makes every value stay in an island. A
//! generic method of a trait's impl for such a type, which no export can take, and what holds
//! such a value in a public field, and an impl of a trait for text that gives such a value
//! borrowing the text, are reached from the island of the crate that names them.

pub struct IslandValue {
    pointer: *const u8,
    label: String,
}

impl IslandValue {
    pub fn new(label: &str) -> Self {
        println!("creating {label}");
        Self {
            pointer: std::ptr::null(),
            label: label.to_owned(),
        }
    }

    pub fn label(&self) -> &str {
        debug_assert!(self.pointer.is_null());
        &self.label
    }

    pub fn rename(&mut self, label: &str) {
        println!("renaming {} to {label}", self.label);
        self.label = label.to_owned();
    }
}

/// A value whose fields are public, and whose raw pointer keeps it in the island: the crates
/// that link it read, build and match its fields in their own code set aside for the island.
pub struct Marked {
    pub pointer: *const u8,
    pub label: String,
    pub count: u32,
}

impl Drop for IslandValue {
    fn drop(&mut self) {
        println!("dropping {}", self.label);
    }
}

/// Numbers kept behind a raw pointer.
pub struct Bag {
    numbers: *mut Vec<u32>,
}

impl Bag {
    pub fn new() -> Bag {
        Bag {
            numbers: Box::into_raw(Box::default()),
        }
    }

    pub fn total(&self) -> u32 {
        // SAFETY: `numbers` is the box `new` made, which only `drop` frees.
        unsafe { (*self.numbers).iter().sum() }
    }
}

impl Default for Bag {
    fn default() -> Bag {
        Bag::new()
    }
}

/// Generic over what it extends from: the crate that extends a bag instantiates it in its own
/// island.
impl Extend<u32> for Bag {
    fn extend<Numbers: IntoIterator<Item = u32>>(&mut self, numbers: Numbers) {
        // SAFETY: as in `total`, and only this borrow reaches the numbers.
        unsafe { (*self.numbers).extend(numbers) };
    }
}

impl Drop for Bag {
    fn drop(&mut self) {
        // SAFETY: as in `total`, and nothing reaches the box after this.
        let numbers = unsafe { Box::from_raw(self.numbers) };
        println!("dropping a bag of {}", numbers.len());
    }
}

/// Generic code that reaches a bag's `extend` through the trait, wherever it fills one.
pub fn fill<Target: Extend<u32>>(into: &mut Target, upto: u32) {
    into.extend(1..=upto);
}

/// Holds a bag in a public field, so its values stay in the island with the bag's.
pub struct Sack {
    pub label: String,
    pub bag: Bag,
}

/// The letters of a text, read through a raw pointer to it: its values stay in the island, and
/// borrow the text.
pub struct Letters<'text> {
    rest: &'text str,
    start: *const u8,
}

impl Iterator for Letters<'_> {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        debug_assert!(!self.start.is_null());
        let letter = self.rest.chars().next()?;
        self.rest = self.rest.get(letter.len_utf8()..)?;
        Some(letter)
    }
}

/// What has letters.
pub trait Lettered {
    fn letters(&self) -> Letters<'_>;
}

/// Gives what borrows the text it is lent, which no export can: the crate that reaches it calls
/// it from its own island.
impl Lettered for str {
    fn letters(&self) -> Letters<'_> {
        Letters {
            rest: self,
            start: self.as_ptr(),
        }
    }
}

/// Generic code that reaches the impl for text through the trait.
pub fn first_letter<Text: Lettered + ?Sized>(text: &Text) -> Option<char> {
    text.letters().next()
}

// A type whose values stay in the library's island: a binary of the package holds them by
// handles, and reads, builds or matches their fields only in its own code set aside for the
// island, which a function that gives back a `&mut` into them cannot be.

/// A labelled number behind a raw pointer.
pub struct Slot {
    pub value: *mut i64,
    pub label: String,
}

impl Slot {
    pub fn new(label: &str) -> Slot {
        Slot {
            value: Box::into_raw(Box::new(0)),
            label: label.to_owned(),
        }
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}

// Types a binary of the package hands to its own island: one with a field only this crate can
// name, and one whose variants may grow, neither of which the binary can build.

/// A sample whose `taken` only this crate can name.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub value: u32,
    taken: bool,
}

impl Sample {
    pub fn new(value: u32) -> Sample {
        Sample {
            value,
            taken: false,
        }
    }

    pub fn taken(&self) -> bool {
        self.taken
    }
}

/// A level that may gain variants.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Level {
    Low,
    High,
}

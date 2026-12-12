/// A moment, every field of it public.
#[derive(Debug, Clone, PartialEq)]
pub struct Stamp {
    pub seconds: u64,
    pub zone: Zone,
}

/// Where a moment is read.
#[derive(Debug, Clone, PartialEq)]
pub enum Zone {
    Utc,
    Offset { minutes: i16 },
}

/// A mark whose author only this crate can name, which a crate reaches through one that
/// re-exports it.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    pub at: u64,
    by: String,
}

impl Mark {
    pub fn new(at: u64, by: &str) -> Mark {
        Mark {
            at,
            by: by.to_owned(),
        }
    }

    pub fn by(&self) -> &str {
        &self.by
    }
}

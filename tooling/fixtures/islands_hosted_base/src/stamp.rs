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

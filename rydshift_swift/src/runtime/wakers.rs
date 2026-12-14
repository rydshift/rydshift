//! The runtime's wakers (`task/Waker.swift`, `task/RawWaker.swift`, `task/Wake.swift`).

/// A declaration of the runtime's of a waker.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Wakers {
    Waker,
    RawWaker,
    RawWakerVTable,
    WakeWitness,
    /// The `From<Arc<W>>` of a waker and of a raw one, generic at the `Wake` of `W` and its glue.
    WakerOfShared,
    RawWakerOfShared,
}

impl Wakers {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Waker => "Waker",
            Self::RawWaker => "RawWaker",
            Self::RawWakerVTable => "RawWakerVTable",
            Self::WakeWitness => "WakeWitness",
            Self::WakerOfShared => "WakerOfShared",
            Self::RawWakerOfShared => "RawWakerOfShared",
        }
    }
}

//! Durations and clocks.

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DurationFunction {
    FromSecs,
    FromMillis,
    AsSecs,
    SubsecMillis,
    AsMillis,
}

impl DurationFunction {
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::time::Duration::from_secs" => Self::FromSecs,
            "core::time::Duration::from_millis" => Self::FromMillis,
            "core::time::Duration::as_secs" => Self::AsSecs,
            "core::time::Duration::subsec_millis" => Self::SubsecMillis,
            "core::time::Duration::as_millis" => Self::AsMillis,
            _ => return None,
        })
    }
}

parsed_items! {
    /// A constant of the standard library whose value is not a scalar.
    pub enum StdConstant {
        DurationZero = "core::time::Duration::ZERO",
        DurationMax = "core::time::Duration::MAX",
        DurationSecond = "core::time::Duration::SECOND",
        DurationMillisecond = "core::time::Duration::MILLISECOND",
        DurationMicrosecond = "core::time::Duration::MICROSECOND",
        DurationNanosecond = "core::time::Duration::NANOSECOND",
        UnixEpoch = "std::time::SystemTime::UNIX_EPOCH" | "std::time::UNIX_EPOCH",
    }
}

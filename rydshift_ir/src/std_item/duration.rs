//! Durations and clocks.

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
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

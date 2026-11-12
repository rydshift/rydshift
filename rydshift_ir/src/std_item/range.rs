//! Range constructors and operations.

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum RangeFunction {
    Inclusive,
    From,
    To,
    ToInclusive,
    Contains(RangeKind),
    IsEmpty(RangeKind),
    Start,
    End,
    IntoInner,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum RangeKind {
    /// `start..end`.
    Exclusive,
    /// `start..=end`.
    Inclusive,
    /// `start..`.
    From,
    /// `..end`.
    To,
    /// `..=end`.
    ToInclusive,
}

impl RangeFunction {
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::ops::range::RangeInclusive::new" => Self::Inclusive,
            "core::ops::range::Range::contains" => Self::Contains(RangeKind::Exclusive),
            "core::ops::range::RangeInclusive::contains" => Self::Contains(RangeKind::Inclusive),
            "core::ops::range::RangeFrom::contains" => Self::Contains(RangeKind::From),
            "core::ops::range::RangeTo::contains" => Self::Contains(RangeKind::To),
            "core::ops::range::RangeToInclusive::contains" => {
                Self::Contains(RangeKind::ToInclusive)
            }
            "core::ops::range::Range::is_empty" => Self::IsEmpty(RangeKind::Exclusive),
            "core::ops::range::RangeInclusive::is_empty" => Self::IsEmpty(RangeKind::Inclusive),
            "core::ops::range::RangeInclusive::start" => Self::Start,
            "core::ops::range::RangeInclusive::end" => Self::End,
            "core::ops::range::RangeInclusive::into_inner" => Self::IntoInner,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::RangeFunction;

    #[test]
    fn parses_range_functions() {
        assert_eq!(
            RangeFunction::parse("core::ops::range::RangeInclusive::new"),
            Some(RangeFunction::Inclusive)
        );
    }
}

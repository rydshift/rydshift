//! Comparison functions.

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum CmpFunction {
    Max,
    Min,
    MinMethod,
    MaxMethod,
    Clamp,
    PartialLt,
    PartialLe,
    PartialGt,
    PartialGe,
    PartialCmp,
    PartialEq,
    PartialNe,
    OrdCmp,
    OrderingThen,
    OrderingThenWith,
    OrderingReverse,
    OrderingIsLt,
    OrderingIsLe,
    OrderingIsGt,
    OrderingIsGe,
    OrderingIsEq,
    OrderingIsNe,
    DiscriminantValue,
}

impl CmpFunction {
    pub fn parse(path: &str) -> Option<Self> {
        match path {
            "core::cmp::max" => Some(Self::Max),
            "core::cmp::min" => Some(Self::Min),
            "core::cmp::Ord::min" => Some(Self::MinMethod),
            "core::cmp::Ord::max" => Some(Self::MaxMethod),
            "core::cmp::Ord::clamp" => Some(Self::Clamp),
            "core::cmp::PartialOrd::lt" => Some(Self::PartialLt),
            "core::cmp::PartialOrd::le" => Some(Self::PartialLe),
            "core::cmp::PartialOrd::gt" => Some(Self::PartialGt),
            "core::cmp::PartialOrd::ge" => Some(Self::PartialGe),
            "core::cmp::PartialOrd::partial_cmp" => Some(Self::PartialCmp),
            "core::cmp::PartialEq::eq" => Some(Self::PartialEq),
            "core::cmp::PartialEq::ne" => Some(Self::PartialNe),
            "core::cmp::Ord::cmp" => Some(Self::OrdCmp),
            "core::cmp::Ordering::then" => Some(Self::OrderingThen),
            "core::cmp::Ordering::then_with" => Some(Self::OrderingThenWith),
            "core::cmp::Ordering::reverse" => Some(Self::OrderingReverse),
            "core::cmp::Ordering::is_lt" => Some(Self::OrderingIsLt),
            "core::cmp::Ordering::is_le" => Some(Self::OrderingIsLe),
            "core::cmp::Ordering::is_gt" => Some(Self::OrderingIsGt),
            "core::cmp::Ordering::is_ge" => Some(Self::OrderingIsGe),
            "core::cmp::Ordering::is_eq" => Some(Self::OrderingIsEq),
            "core::cmp::Ordering::is_ne" => Some(Self::OrderingIsNe),
            "core::intrinsics::discriminant_value" => Some(Self::DiscriminantValue),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CmpFunction;

    #[test]
    fn parses_comparison_functions() {
        assert_eq!(CmpFunction::parse("core::cmp::max"), Some(CmpFunction::Max));
        assert_eq!(CmpFunction::parse("core::cmp::unknown"), None);
    }
}

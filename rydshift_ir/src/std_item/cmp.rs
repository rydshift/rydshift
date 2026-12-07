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
    /// `Eq::assert_receiver_is_total_eq`: nothing, but where the program's impl writes its own.
    AssertReceiverIsTotalEq,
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
            "core::cmp::Eq::assert_receiver_is_total_eq" => Some(Self::AssertReceiverIsTotalEq),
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

/// A method of `Eq` an impl may write: Rust's deprecated one, which a call reaches, and the
/// derive's, which only its expansion calls.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EqMethod {
    AssertReceiverIsTotalEq,
    AssertFieldsAreEq,
}

impl EqMethod {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "assert_receiver_is_total_eq" => Some(Self::AssertReceiverIsTotalEq),
            "assert_fields_are_eq" => Some(Self::AssertFieldsAreEq),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CmpFunction, EqMethod};

    #[test]
    fn parses_comparison_functions() {
        assert_eq!(CmpFunction::parse("core::cmp::max"), Some(CmpFunction::Max));
        assert_eq!(CmpFunction::parse("core::cmp::unknown"), None);
    }

    #[test]
    fn parses_eq_methods() {
        assert_eq!(
            EqMethod::parse("assert_receiver_is_total_eq"),
            Some(EqMethod::AssertReceiverIsTotalEq)
        );
        assert_eq!(EqMethod::parse("eq"), None);
    }
}

//! The runtime's `Ordering` values and its `Cmp` comparisons and choices.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderingMember {
    Less,
    Equal,
    Greater,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderingMethod {
    Then,
    ThenWith,
    Reverse,
    IsLt,
    IsLe,
    IsGt,
    IsGe,
    IsEq,
    IsNe,
}

impl OrderingMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            // Not `then`: a module with that export is taken for a promise when it is awaited.
            Self::Then => "then_",
            Self::ThenWith => "thenWith",
            Self::Reverse => "reverse",
            Self::IsLt => "isLt",
            Self::IsLe => "isLe",
            Self::IsGt => "isGt",
            Self::IsGe => "isGe",
            Self::IsEq => "isEq",
            Self::IsNe => "isNe",
        }
    }
}

impl OrderingMember {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Less => "Less",
            Self::Equal => "Equal",
            Self::Greater => "Greater",
        }
    }
}

/// A comparison of the runtime's `Cmp`, which calls the record's own method where it has one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CmpRelation {
    Lt,
    Le,
    Gt,
    Ge,
    Ne,
}

/// A choice between values of the runtime's `Cmp`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CmpChoice {
    Max,
    Min,
    Clamp,
}

impl CmpChoice {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Max => "max",
            Self::Min => "min",
            Self::Clamp => "clamp",
        }
    }
}

impl CmpRelation {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Lt => "lt",
            Self::Le => "le",
            Self::Gt => "gt",
            Self::Ge => "ge",
            Self::Ne => "ne",
        }
    }
}

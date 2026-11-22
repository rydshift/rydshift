//! The runtime's `IntegerCrossing` namespace: how an integer crosses between a program that holds
//! it otherwise and the runtime.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CrossingMethod {
    Wide,
    WideHybrid,
    WideSigned,
    WideSignedHybrid,
    Narrow,
    NarrowHybrid,
    /// A count only whether it reaches a length matters of, clamped to the greatest number.
    NarrowCount,
    NarrowCountHybrid,
    NarrowSigned,
    NarrowSignedHybrid,
    BigU64,
    BigI64,
    BigU128,
    BigI128,
    Rounded,
    Same,
    Pair,
    Triple,
    Tuple,
    Range,
    Iterator,
    InteriorNul,
    NarrowRange,
    NarrowRangeHybrid,
}

impl CrossingMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Wide => "wide",
            Self::WideHybrid => "wideHybrid",
            Self::WideSigned => "wideSigned",
            Self::WideSignedHybrid => "wideSignedHybrid",
            Self::Narrow => "narrow",
            Self::NarrowHybrid => "narrowHybrid",
            Self::NarrowCount => "narrowCount",
            Self::NarrowCountHybrid => "narrowCountHybrid",
            Self::NarrowSigned => "narrowSigned",
            Self::NarrowSignedHybrid => "narrowSignedHybrid",
            Self::BigU64 => "bigU64",
            Self::BigI64 => "bigI64",
            Self::BigU128 => "bigU128",
            Self::BigI128 => "bigI128",
            Self::Rounded => "rounded",
            Self::Same => "same",
            Self::Pair => "pair",
            Self::Triple => "triple",
            Self::Tuple => "tuple",
            Self::Range => "range",
            Self::Iterator => "iterator",
            Self::InteriorNul => "interiorNul",
            Self::NarrowRange => "narrowRange",
            Self::NarrowRangeHybrid => "narrowRangeHybrid",
        }
    }
}

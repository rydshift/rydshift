//! The runtime's `IntegerCrossing` namespace: how an integer crosses between a program that holds
//! it otherwise and the runtime.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CrossingMethod {
    Wide,
    WideSigned,
    Narrow,
    NarrowSigned,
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
    NarrowRange,
}

impl CrossingMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Wide => "wide",
            Self::WideSigned => "wideSigned",
            Self::Narrow => "narrow",
            Self::NarrowSigned => "narrowSigned",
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
            Self::NarrowRange => "narrowRange",
        }
    }
}

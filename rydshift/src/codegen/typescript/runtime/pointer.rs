//! The runtime's `PointerSized` namespace: how an `isize` or a `usize` crosses between a crate
//! that holds them as bigints and the runtime, which takes and gives them as numbers.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PointerSizedMethod {
    Wide,
    WideSigned,
    Narrow,
    NarrowSigned,
    Same,
    Pair,
    Triple,
    NarrowRange,
}

impl PointerSizedMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Wide => "wide",
            Self::WideSigned => "wideSigned",
            Self::Narrow => "narrow",
            Self::NarrowSigned => "narrowSigned",
            Self::Same => "same",
            Self::Pair => "pair",
            Self::Triple => "triple",
            Self::NarrowRange => "narrowRange",
        }
    }
}

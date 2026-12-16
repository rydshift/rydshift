//! What TypeScript narrows a place to once a condition has tested it, and how a closure, which
//! keeps no narrowing but that of a local, reads it.

use super::{Holding, PatternIndex, PatternPlace};

impl PatternPlace {
    pub(crate) fn without_narrowing(&self) -> Self {
        match self {
            Self::Local(name) => Self::Local(name.clone()),
            Self::Field(base, key) => base.without_narrowing().field(key.clone()),
            Self::Index(base, index) => {
                Self::Index(Box::new(base.without_narrowing()), index.clone())
            }
            Self::RefValue(base) => Self::RefValue(Box::new(base.without_narrowing())),
            Self::SomePayload(base, payload) => {
                let mut payload = payload.clone();
                payload.holding = match payload.holding {
                    Holding::Bare | Holding::Unnarrowed => Holding::Unnarrowed,
                    Holding::Boxed => Holding::Boxed,
                };
                Self::SomePayload(Box::new(base.without_narrowing()), payload)
            }
            Self::ObjectDeref(base) => Self::ObjectDeref(Box::new(base.without_narrowing())),
            Self::GenericDeref(base) => Self::GenericDeref(Box::new(base.without_narrowing())),
            Self::Given(base, given) => {
                Self::Given(Box::new(base.without_narrowing()), given.clone())
            }
            Self::Valued(base) => Self::Valued(Box::new(base.without_narrowing())),
        }
    }

    pub(crate) fn narrows(&self) -> bool {
        match self {
            Self::Local(_) => true,
            Self::Field(base, _)
            | Self::RefValue(base)
            | Self::ObjectDeref(base)
            | Self::Valued(base) => base.narrows(),
            Self::SomePayload(base, payload) => match payload.holding {
                Holding::Bare => base.narrows(),
                Holding::Unnarrowed | Holding::Boxed => false,
            },
            // An element a tuple is read at by number is a member TypeScript narrows.
            Self::Index(base, PatternIndex::Number(_)) => base.narrows(),
            Self::Index(_, PatternIndex::SliceNumber(_) | PatternIndex::FromEnd(_))
            | Self::GenericDeref(_)
            | Self::Given(_, _) => false,
        }
    }
}

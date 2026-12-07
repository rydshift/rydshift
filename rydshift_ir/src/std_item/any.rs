//! `Any` and `TypeId`: a type's identity, and a trait object told apart by it.

parsed_items! {
    /// What reads or compares the identity of a type. A method of `dyn Any` is the same for
    /// `dyn Any + Send` and `dyn Any + Send + Sync`, and one of `dyn Error` for each of its own.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum AnyFunction {
        TypeOf = "core::any::TypeId::of",
        Is = "dyn core::any::Any::is",
        DowncastRef = "dyn core::any::Any::downcast_ref",
        DowncastMut = "dyn core::any::Any::downcast_mut",
        BoxDowncast = "alloc::boxed::Box::downcast",
        ErrorIs = "dyn core::error::Error::is",
        ErrorDowncastRef = "dyn core::error::Error::downcast_ref",
        ErrorDowncastMut = "dyn core::error::Error::downcast_mut",
        ErrorBoxDowncast = "dyn core::error::Error::downcast",
    }
}

/// What a downcast gives of a trait object whose value is of the type it names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Downcast {
    /// Whether it is.
    Is,
    /// A shared borrow of the value.
    Ref,
    /// A mutable borrow of the value.
    Mut,
    /// A box of the value, out of the box of the object, or that box back.
    Boxed,
}

/// The trait object a downcast reads the identity of the value of: a `dyn Any`'s is its
/// vtable's `type_id`, and a `dyn Error`'s its vtable's hidden `type_id`, which the object keeps
/// beside the layout of its value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Identified {
    Any,
    Error,
}

impl AnyFunction {
    /// What the function gives, of which trait object, where it is a downcast.
    pub const fn downcast(self) -> Option<(Downcast, Identified)> {
        match self {
            AnyFunction::TypeOf => None,
            AnyFunction::Is => Some((Downcast::Is, Identified::Any)),
            AnyFunction::DowncastRef => Some((Downcast::Ref, Identified::Any)),
            AnyFunction::DowncastMut => Some((Downcast::Mut, Identified::Any)),
            AnyFunction::BoxDowncast => Some((Downcast::Boxed, Identified::Any)),
            AnyFunction::ErrorIs => Some((Downcast::Is, Identified::Error)),
            AnyFunction::ErrorDowncastRef => Some((Downcast::Ref, Identified::Error)),
            AnyFunction::ErrorDowncastMut => Some((Downcast::Mut, Identified::Error)),
            AnyFunction::ErrorBoxDowncast => Some((Downcast::Boxed, Identified::Error)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AnyFunction, Downcast, Identified};

    #[test]
    fn parses_downcasts_of_error_objects() {
        assert_eq!(
            AnyFunction::parse("dyn core::error::Error::downcast_ref")
                .and_then(AnyFunction::downcast),
            Some((Downcast::Ref, Identified::Error))
        );
        assert_eq!(
            AnyFunction::parse("dyn core::error::Error::downcast").and_then(AnyFunction::downcast),
            Some((Downcast::Boxed, Identified::Error))
        );
        assert_eq!(
            AnyFunction::parse("core::any::TypeId::of").and_then(AnyFunction::downcast),
            None
        );
    }
}

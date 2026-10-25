//! `Any` and `TypeId`: a type's identity, and a trait object told apart by it.

parsed_items! {
    /// What reads or compares the identity of a type. A method of `dyn Any` is the same for
    /// `dyn Any + Send` and `dyn Any + Send + Sync`.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum AnyFunction {
        TypeOf = "core::any::TypeId::of",
        Is = "dyn core::any::Any::is",
        DowncastRef = "dyn core::any::Any::downcast_ref",
        DowncastMut = "dyn core::any::Any::downcast_mut",
        BoxDowncast = "alloc::boxed::Box::downcast",
    }
}

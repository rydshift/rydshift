//! Members of a trait object, of its vtable, and of the runtime's `Dyn` namespace.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DynField {
    Data,
    Vtable,
}

impl DynField {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Data => "data",
            Self::Vtable => "vtable",
        }
    }
}

/// How the value a trait object owns is dropped.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DynDrop {
    /// The vtable member that holds the owned value's drop glue.
    Glue,
    /// The runtime function that runs that glue.
    Run,
}

impl DynDrop {
    pub const fn as_str(self) -> &'static str {
        match self {
            // No method has this name: a method's name has no underscore once it is in camel case.
            Self::Glue => "drop_glue",
            Self::Run => "drop",
        }
    }
}

/// Members of the runtime's `Closure`, which keeps what a closure owns.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClosureMethod {
    Owning,
    Drop,
}

impl ClosureMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Owning => "owning",
            Self::Drop => "drop",
        }
    }
}

/// The runtime function that builds the formatting record of a trait object behind wrappers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DynRecord {
    Wrapped,
}

impl DynRecord {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Wrapped => "wrapped",
        }
    }
}

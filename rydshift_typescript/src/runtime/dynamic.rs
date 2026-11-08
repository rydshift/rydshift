//! Members of a trait object, of its vtable, and of the runtime's `Dyn` namespace.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DynField {
    Data,
    Layout,
    Vtable,
}

impl DynField {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Data => "data",
            Self::Layout => "layout",
            Self::Vtable => "vtable",
        }
    }
}

/// How the value a trait object owns is dropped.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DynDrop {
    /// The runtime's symbol a vtable keys the owned value's drop glue by.
    Glue,
    /// The runtime function that runs that glue.
    Run,
}

impl DynDrop {
    pub const fn as_str(self) -> &'static str {
        match self {
            // A symbol, so no member named by a trait can be it.
            Self::Glue => "DROP_GLUE",
            Self::Run => "drop",
        }
    }
}

/// Members of the runtime's `Destructor`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DestructorMember {
    /// The symbol a value keeps the records of its destructor's bounds under.
    Records,
    /// The symbol a value keeps the layouts its destructor reads under.
    Layouts,
}

impl DestructorMember {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Records => "RECORDS",
            Self::Layouts => "LAYOUTS",
        }
    }
}

/// Members of the runtime's `Closure`, which keeps what a closure owns.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClosureMethod {
    Owning,
    Drop,
    /// A closure that holds values a clone copies, with how it is made again.
    Remade,
}

impl ClosureMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Owning => "owning",
            Self::Drop => "drop",
            Self::Remade => "remade",
        }
    }
}

/// What tells a `dyn Any` apart: the identity its record holds, and the runtime's test of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AnyMember {
    TypeId,
    Holds,
    DowncastMut,
}

impl AnyMember {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TypeId => "typeId",
            Self::Holds => "holds",
            Self::DowncastMut => "downcastMut",
        }
    }
}

/// The runtime function that builds the formatting record of a trait object behind wrappers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DynRecord {
    Wrapped,
    IsWrappedRc,
    DropWrappedRc,
}

impl DynRecord {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Wrapped => "wrapped",
            Self::IsWrappedRc => "isWrappedRc",
            Self::DropWrappedRc => "dropWrappedRc",
        }
    }
}

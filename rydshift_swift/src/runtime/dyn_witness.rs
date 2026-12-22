//! The witnesses of the runtime's trait objects of the standard library's traits that generated
//! code names.

/// A witness of a trait object of a trait of the standard library's.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum DynWitness {
    Debug,
    Octal,
    LowerHex,
    UpperHex,
    Binary,
    LowerExp,
    UpperExp,
    Pointer,
    Hasher,
    IoWrite,
    FmtWrite,
    PartialEq,
    PartialOrd,
    Deref,
    DerefMut,
    Index,
    IndexMut,
    Assign,
    Auto,
    BuildHasher,
    AsRef,
    Borrow,
    AsMut,
    BorrowMut,
    ToString,
    Display,
    Error,
    Any,
}

impl DynWitness {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            DynWitness::Debug => "DynDebug",
            DynWitness::Octal => "DynOctal",
            DynWitness::LowerHex => "DynLowerHex",
            DynWitness::UpperHex => "DynUpperHex",
            DynWitness::Binary => "DynBinary",
            DynWitness::LowerExp => "DynLowerExp",
            DynWitness::UpperExp => "DynUpperExp",
            DynWitness::Pointer => "DynPointer",
            DynWitness::Hasher => "DynHasher",
            DynWitness::IoWrite => "DynIoWrite",
            DynWitness::FmtWrite => "DynFmtWrite",
            DynWitness::PartialEq => "DynPartialEq",
            DynWitness::PartialOrd => "DynPartialOrd",
            DynWitness::Deref => "DynDeref",
            DynWitness::DerefMut => "DynDerefMut",
            DynWitness::Index => "DynIndex",
            DynWitness::IndexMut => "DynIndexMut",
            DynWitness::Assign => "DynAssign",
            DynWitness::Auto => "DynAuto",
            DynWitness::BuildHasher => "DynBuildHasher",
            DynWitness::AsRef => "DynAsRef",
            DynWitness::Borrow => "DynBorrow",
            DynWitness::AsMut => "DynAsMut",
            DynWitness::BorrowMut => "DynBorrowMut",
            DynWitness::ToString => "DynToString",
            DynWitness::Display => "DynDisplay",
            DynWitness::Error => "DynError",
            DynWitness::Any => "DynAny",
        }
    }
}

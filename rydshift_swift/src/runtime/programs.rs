//! The witnesses of the runtime's that read another trait of a value of the program's, which a
//! function generic code holds was made of, through the function: `OwningProgram*.swift`.

/// A witness of a value of the program's other trait, read through the function made of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ProgramWitness {
    Debug,
    Display,
    Octal,
    LowerHex,
    UpperHex,
    Binary,
    LowerExp,
    UpperExp,
    Pointer,
    PartialEq,
    PartialOrd,
    Ord,
    OrdOwn,
    Hash,
    IoWrite,
    IoRead,
    IoBufRead,
}

impl ProgramWitness {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Debug => "ProgramDebug",
            Self::Display => "ProgramDisplay",
            Self::Octal => "ProgramOctal",
            Self::LowerHex => "ProgramLowerHex",
            Self::UpperHex => "ProgramUpperHex",
            Self::Binary => "ProgramBinary",
            Self::LowerExp => "ProgramLowerExp",
            Self::UpperExp => "ProgramUpperExp",
            Self::Pointer => "ProgramPointer",
            Self::PartialEq => "ProgramPartialEq",
            Self::PartialOrd => "ProgramPartialOrd",
            Self::Ord => "ProgramOrd",
            Self::OrdOwn => "ProgramOrdOwn",
            Self::Hash => "ProgramHash",
            Self::IoWrite => "ProgramIoWrite",
            Self::IoRead => "ProgramIoRead",
            Self::IoBufRead => "ProgramIoBufRead",
        }
    }
}

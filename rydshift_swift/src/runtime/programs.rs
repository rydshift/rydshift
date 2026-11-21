//! What generated code names of the runtime for a value of the program's that a function generic
//! code holds was made of: what holds it, and the witnesses that read each other trait of the
//! value through it (`OwningProgram*.swift`).

use rydshift_ir::operator::{BinaryOp, UnaryOp};

/// An operator of arithmetic, whose trait a value of the program's may implement: what a binary
/// operator is where it is no comparison.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Arithmetic {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

impl Arithmetic {
    pub(crate) const fn of(op: BinaryOp) -> Option<Self> {
        Some(match op {
            BinaryOp::Add => Self::Add,
            BinaryOp::Sub => Self::Sub,
            BinaryOp::Mul => Self::Mul,
            BinaryOp::Div => Self::Div,
            BinaryOp::Rem => Self::Rem,
            BinaryOp::BitAnd => Self::BitAnd,
            BinaryOp::BitOr => Self::BitOr,
            BinaryOp::BitXor => Self::BitXor,
            BinaryOp::Shl => Self::Shl,
            BinaryOp::Shr => Self::Shr,
            BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge => return None,
        })
    }
}

/// What a witness of another trait of a value of the program's is generic at beside the witness
/// of the value's own impl.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Form {
    /// What holds the value.
    Held,
    /// What makes the function of a new value, as it makes one.
    Made,
    /// What holds the value, and the sides of its right-hand side and its output.
    Operator,
    /// What holds the value, and the side of its right-hand side.
    Assign,
    /// What holds the value, and the side of its output.
    Unary,
}

/// A name of the runtime's for a value of the program's held as a function.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ProgramName {
    /// The protocol of what holds the value, which the runtime's `Owning` conforms to.
    Holder,
    /// The protocol of what makes the holder of a new value of the type.
    Making,
    /// A type an operator's trait names that is not the program's type, taken as it is.
    AsIs,
    /// The program's type an operator's trait names, read through what holds it.
    HeldSide,
    Default,
    From,
    TryFrom,
    FromStr,
    FromIterator,
    Sum,
    Product,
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
    Hasher,
    BuildHasher,
    Clone,
    Copy,
    IoWrite,
    IoRead,
    IoBufRead,
    IoSeek,
    FmtWrite,
    Iterator,
    DoubleEndedIterator,
    ExactSizeIterator,
    IntoIterator,
    Extend,
    Error,
    ToString,
    Into,
    TryInto,
    AsRef,
    AsMut,
    Borrow,
    BorrowMut,
    Deref,
    DerefMut,
    Index,
    IndexMut,
    SliceIndex,
    RangeBounds,
    Termination,
    Any,
    /// An arithmetic operator's trait, `Add` and the rest.
    Operator(Arithmetic),
    /// An assigning operator's trait, `AddAssign` and the rest.
    Assign(Arithmetic),
    Unary(UnaryOp),
}

impl ProgramName {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Holder => "ProgramHolder",
            Self::Making => "ProgramMaking",
            Self::AsIs => "ProgramAsIs",
            Self::HeldSide => "ProgramHeld",
            Self::Default => "ProgramDefault",
            Self::From => "ProgramFrom",
            Self::TryFrom => "ProgramTryFrom",
            Self::FromStr => "ProgramFromStr",
            Self::FromIterator => "ProgramFromIterator",
            Self::Sum => "ProgramSum",
            Self::Product => "ProgramProduct",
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
            Self::Hasher => "ProgramHasher",
            Self::BuildHasher => "ProgramBuildHasher",
            Self::Clone => "ProgramClone",
            Self::Copy => "ProgramCopy",
            Self::IoWrite => "ProgramIoWrite",
            Self::IoRead => "ProgramIoRead",
            Self::IoBufRead => "ProgramIoBufRead",
            Self::IoSeek => "ProgramIoSeek",
            Self::FmtWrite => "ProgramFmtWrite",
            Self::Iterator => "ProgramIterator",
            Self::DoubleEndedIterator => "ProgramDoubleEndedIterator",
            Self::ExactSizeIterator => "ProgramExactSizeIterator",
            Self::IntoIterator => "ProgramIntoIterator",
            Self::Extend => "ProgramExtend",
            Self::Error => "ProgramError",
            Self::ToString => "ProgramToString",
            Self::Into => "ProgramInto",
            Self::TryInto => "ProgramTryInto",
            Self::AsRef => "ProgramAsRef",
            Self::AsMut => "ProgramAsMut",
            Self::Borrow => "ProgramBorrow",
            Self::BorrowMut => "ProgramBorrowMut",
            Self::Deref => "ProgramDeref",
            Self::DerefMut => "ProgramDerefMut",
            Self::Index => "ProgramIndex",
            Self::IndexMut => "ProgramIndexMut",
            Self::SliceIndex => "ProgramSliceIndex",
            Self::RangeBounds => "ProgramRangeBounds",
            Self::Termination => "ProgramTermination",
            Self::Any => "ProgramAny",
            Self::Operator(op) => match op {
                Arithmetic::Add => "ProgramAdd",
                Arithmetic::Sub => "ProgramSub",
                Arithmetic::Mul => "ProgramMul",
                Arithmetic::Div => "ProgramDiv",
                Arithmetic::Rem => "ProgramRem",
                Arithmetic::BitAnd => "ProgramBitAnd",
                Arithmetic::BitOr => "ProgramBitOr",
                Arithmetic::BitXor => "ProgramBitXor",
                Arithmetic::Shl => "ProgramShl",
                Arithmetic::Shr => "ProgramShr",
            },
            Self::Assign(op) => match op {
                Arithmetic::Add => "ProgramAddAssign",
                Arithmetic::Sub => "ProgramSubAssign",
                Arithmetic::Mul => "ProgramMulAssign",
                Arithmetic::Div => "ProgramDivAssign",
                Arithmetic::Rem => "ProgramRemAssign",
                Arithmetic::BitAnd => "ProgramBitAndAssign",
                Arithmetic::BitOr => "ProgramBitOrAssign",
                Arithmetic::BitXor => "ProgramBitXorAssign",
                Arithmetic::Shl => "ProgramShlAssign",
                Arithmetic::Shr => "ProgramShrAssign",
            },
            Self::Unary(UnaryOp::Neg) => "ProgramNeg",
            Self::Unary(UnaryOp::Not) => "ProgramNot",
        }
    }

    /// What the witness is generic at beside the witness of the value's own impl; none for the
    /// protocols and the sides, which are no witness of a trait.
    pub(crate) const fn form(self) -> Option<Form> {
        Some(match self {
            Self::Holder | Self::Making | Self::AsIs | Self::HeldSide => return None,
            Self::Default
            | Self::From
            | Self::TryFrom
            | Self::FromStr
            | Self::FromIterator
            | Self::Sum
            | Self::Product => Form::Made,
            Self::Operator(_) => Form::Operator,
            Self::Assign(_) => Form::Assign,
            Self::Unary(_) => Form::Unary,
            Self::Debug
            | Self::Display
            | Self::Octal
            | Self::LowerHex
            | Self::UpperHex
            | Self::Binary
            | Self::LowerExp
            | Self::UpperExp
            | Self::Pointer
            | Self::PartialEq
            | Self::PartialOrd
            | Self::Ord
            | Self::OrdOwn
            | Self::Hash
            | Self::Hasher
            | Self::BuildHasher
            | Self::Clone
            | Self::Copy
            | Self::IoWrite
            | Self::IoRead
            | Self::IoBufRead
            | Self::IoSeek
            | Self::FmtWrite
            | Self::Iterator
            | Self::DoubleEndedIterator
            | Self::ExactSizeIterator
            | Self::IntoIterator
            | Self::Extend
            | Self::Error
            | Self::ToString
            | Self::Into
            | Self::TryInto
            | Self::AsRef
            | Self::AsMut
            | Self::Borrow
            | Self::BorrowMut
            | Self::Deref
            | Self::DerefMut
            | Self::Index
            | Self::IndexMut
            | Self::SliceIndex
            | Self::RangeBounds
            | Self::Termination
            | Self::Any => Form::Held,
        })
    }
}

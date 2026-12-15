//! What generated code names of the runtime for a value of the program's that a function generic
//! code holds was made of: what holds it, and the witnesses that read each other trait of the
//! value through it (`OwningProgram*.swift`).

use rydshift_ir::operator::{BinaryOp, UnaryOp};
use rydshift_ir::std_item::descriptors::DescriptorTrait;
use rydshift_ir::types::StdAssociatedType;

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
    /// What holds the value, and the side of each type the trait names.
    HeldSided(&'static [SideMember]),
    /// What makes the function of a new value, and the side of each type the trait names.
    MadeSided(&'static [SideMember]),
    /// How the impl's value is reached through what holds it, and the side of each type.
    Through(&'static [SideMember]),
    /// What holds the value alone: a witness of the value's own type that is what holds it.
    Itself,
    /// What makes the function of a new value, and the glue of the values it gathers.
    MadeOfValues,
    /// What holds the value, and the glue of the values it gathers.
    HeldOfValues,
}

impl Form {
    /// The types a witness of the form takes a side for, in its order.
    pub(crate) const fn sides(self) -> &'static [SideMember] {
        match self {
            Self::HeldSided(sides) | Self::MadeSided(sides) | Self::Through(sides) => sides,
            Self::Held | Self::Made | Self::Itself | Self::MadeOfValues | Self::HeldOfValues => &[],
        }
    }
}

/// Where the type a side of a witness crosses is: the trait's argument, or an associated type of
/// the impl's.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum SideOf {
    Argument,
    Associated(StdAssociatedType),
}

/// What a side gives a value of the type back from: what holds the value, nothing where none is
/// at hand, or the iterator the impl made, either of which a maker makes the function in place
/// of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum SideHolder {
    Held,
    Nothing,
    IntoIter,
}

/// A type a witness takes a side for: the member of the impl's witness that names it, where it
/// is, and what a value of it is given back from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct SideMember {
    pub(crate) member: &'static [&'static str],
    pub(crate) of: SideOf,
    pub(crate) holder: SideHolder,
}

const fn side(member: &'static [&'static str], of: SideOf, holder: SideHolder) -> SideMember {
    SideMember { member, of, holder }
}

const RHS: SideMember = side(&["Rhs"], SideOf::Argument, SideHolder::Held);
const OUTPUT: SideMember = side(
    &["Output"],
    SideOf::Associated(StdAssociatedType::Output),
    SideHolder::Held,
);
const ITEM: SideMember = side(
    &["Item"],
    SideOf::Associated(StdAssociatedType::Item),
    SideHolder::Held,
);
const BOUND_ITEM: SideMember = side(
    &["Bound0", "Item"],
    SideOf::Associated(StdAssociatedType::Item),
    SideHolder::Held,
);
const OTHER: SideMember = side(&["Other"], SideOf::Argument, SideHolder::Held);
const TARGET: SideMember = side(&["Target"], SideOf::Argument, SideHolder::Held);
const TARGET_ERROR: SideMember = side(
    &["Error"],
    SideOf::Associated(StdAssociatedType::Error),
    SideHolder::Held,
);
const SOURCE: SideMember = side(&["Source"], SideOf::Argument, SideHolder::Nothing);
const SOURCE_ERROR: SideMember = side(
    &["Error"],
    SideOf::Associated(StdAssociatedType::Error),
    SideHolder::Nothing,
);
const MADE_ITEM: SideMember = side(
    &["Item"],
    SideOf::Associated(StdAssociatedType::Item),
    SideHolder::IntoIter,
);

/// A name of the runtime's for a value of the program's held as a function.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ProgramName {
    /// The protocol of what holds the value, which the runtime's `Owning` conforms to.
    Holder,
    /// The protocol of what makes the holder of a new value of the type.
    Making,
    /// The makers registered by the code that hands generic code a value of a type of the
    /// program's that names one of its parameters, and the maker that reads them.
    Makers,
    Registered,
    /// How generic code calls the function a maker makes.
    CalledByFn,
    CalledByFnMut,
    CalledByFnOnce,
    /// `AsRef`, `AsMut`, `Index` and `IndexMut` that lend a value of the value's own type.
    AsRefSelf,
    AsMutSelf,
    IndexOfSelf,
    IndexMutOfSelf,
    /// `Deref` and `DerefMut` whose target is the value's own type, and `Index` by it.
    DerefSelf,
    DerefMutSelf,
    IndexBySelf,
    /// `Sum`, `Product`, `FromIterator` and `Extend` of values of the value's own type.
    SumSelf,
    ProductSelf,
    FromIteratorSelf,
    ExtendSelf,
    /// `Borrow`, `BorrowMut`, `From` and `Into` of the value's type itself, which every type has.
    BorrowSelf,
    BorrowMutSelf,
    FromSelf,
    IntoSelf,
    /// The glue of a value of the program's, by what its maker makes of it.
    MadeGlue,
    /// The protocol of how a witness takes or gives a type its trait names.
    Side,
    /// A type a trait names that is not the program's type, taken as it is.
    AsIs,
    /// The program's type a trait names, read through what holds it.
    HeldSide,
    /// The program's type a trait names where no holder of the value is at hand, given back as its
    /// maker makes it.
    MadeSide,
    /// How a forwarder reaches the impl's value: through what holds it.
    Through,
    Default,
    From,
    TryFrom,
    Future,
    /// `ToOwned` of an impl whose owned form is its own type, and of one whose is another.
    ToOwnedSelf,
    ToOwned,
    Try,
    FromResidual,
    Residual,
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
    Descriptor(DescriptorTrait),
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
            Self::Makers => "ProgramMakers",
            Self::Registered => "ProgramRegistered",
            Self::CalledByFn => "ProgramCalledByFn",
            Self::CalledByFnMut => "ProgramCalledByFnMut",
            Self::CalledByFnOnce => "ProgramCalledByFnOnce",
            Self::AsRefSelf => "ProgramAsRefSelf",
            Self::AsMutSelf => "ProgramAsMutSelf",
            Self::IndexOfSelf => "ProgramIndexOfSelf",
            Self::IndexMutOfSelf => "ProgramIndexMutOfSelf",
            Self::DerefSelf => "ProgramDerefSelf",
            Self::DerefMutSelf => "ProgramDerefMutSelf",
            Self::IndexBySelf => "ProgramIndexBySelf",
            Self::SumSelf => "ProgramSumSelf",
            Self::ProductSelf => "ProgramProductSelf",
            Self::FromIteratorSelf => "ProgramFromIteratorSelf",
            Self::ExtendSelf => "ProgramExtendSelf",
            Self::BorrowSelf => "ProgramBorrowSelf",
            Self::BorrowMutSelf => "ProgramBorrowMutSelf",
            Self::FromSelf => "ProgramFromSelf",
            Self::IntoSelf => "ProgramIntoSelf",
            Self::MadeGlue => "ProgramMadeGlue",
            Self::Side => "ProgramSide",
            Self::AsIs => "ProgramAsIs",
            Self::HeldSide => "ProgramHeld",
            Self::MadeSide => "ProgramMadeSide",
            Self::Through => "ProgramThrough",
            Self::Default => "ProgramDefault",
            Self::Future => "ProgramFuture",
            Self::ToOwnedSelf => "ProgramToOwnedSelf",
            Self::ToOwned => "ProgramToOwned",
            Self::Try => "ProgramTry",
            Self::FromResidual => "ProgramFromResidual",
            Self::Residual => "ProgramResidual",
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
            Self::Descriptor(DescriptorTrait::AsFd) => "ProgramAsFd",
            Self::Descriptor(DescriptorTrait::AsRawFd) => "ProgramAsRawFd",
            Self::Descriptor(DescriptorTrait::FromRawFd) => "ProgramFromRawFd",
            Self::Descriptor(DescriptorTrait::IntoRawFd) => "ProgramIntoRawFd",
            Self::Descriptor(DescriptorTrait::IsTerminal) => "ProgramIsTerminal",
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
            Self::Holder
            | Self::Making
            | Self::Makers
            | Self::Registered
            | Self::CalledByFn
            | Self::CalledByFnMut
            | Self::CalledByFnOnce
            | Self::MadeGlue
            | Self::Side
            | Self::AsIs
            | Self::HeldSide
            | Self::MadeSide
            | Self::Through => return None,
            Self::Default
            | Self::ToOwned
            | Self::Try
            | Self::FromResidual
            | Self::Residual
            | Self::FromStr
            | Self::FromIterator
            | Self::Sum
            | Self::Product
            | Self::Descriptor(DescriptorTrait::FromRawFd) => Form::Made,
            Self::BorrowSelf | Self::BorrowMutSelf | Self::FromSelf | Self::IntoSelf => {
                Form::Itself
            }
            Self::SumSelf | Self::ProductSelf | Self::FromIteratorSelf => Form::MadeOfValues,
            Self::ExtendSelf => Form::HeldOfValues,
            Self::From => Form::MadeSided(&[SOURCE]),
            Self::TryFrom => Form::MadeSided(&[SOURCE, SOURCE_ERROR]),
            Self::Operator(_) => Form::HeldSided(&[RHS, OUTPUT]),
            Self::Assign(_) => Form::HeldSided(&[RHS]),
            Self::Unary(_) => Form::HeldSided(&[OUTPUT]),
            Self::PartialEq | Self::PartialOrd => Form::HeldSided(&[OTHER]),
            Self::Into => Form::HeldSided(&[TARGET]),
            Self::TryInto => Form::HeldSided(&[TARGET, TARGET_ERROR]),
            Self::IntoIterator => Form::HeldSided(&[MADE_ITEM]),
            Self::Iterator => Form::Through(&[ITEM]),
            Self::DoubleEndedIterator | Self::ExactSizeIterator => Form::Through(&[BOUND_ITEM]),
            Self::Debug
            | Self::Display
            | Self::Octal
            | Self::LowerHex
            | Self::UpperHex
            | Self::Binary
            | Self::LowerExp
            | Self::UpperExp
            | Self::Pointer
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
            | Self::Extend
            | Self::Error
            | Self::ToString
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
            | Self::Future
            | Self::AsRefSelf
            | Self::AsMutSelf
            | Self::IndexOfSelf
            | Self::IndexMutOfSelf
            | Self::DerefSelf
            | Self::DerefMutSelf
            | Self::IndexBySelf
            | Self::ToOwnedSelf
            | Self::Any
            | Self::Descriptor(
                DescriptorTrait::AsFd
                | DescriptorTrait::AsRawFd
                | DescriptorTrait::IntoRawFd
                | DescriptorTrait::IsTerminal,
            ) => Form::Held,
        })
    }
}

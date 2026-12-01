//! The members of a trait record: the record of each trait a record holds of another, and the
//! methods a record has.

use rydshift_ir::operator::{BinaryOp, UnaryOp};
use rydshift_ir::std_item::fmt::Written;
use rydshift_ir::std_item::io::{BufReadMethod, IoReadMethod, IoWriteMethod, SeekMethod};
use rydshift_ir::std_item::traits::ViewTrait;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TraitRecordMember {
    Add,
    /// `Add` of `Cow<str>` and `&str`, and of two `Cow<str>`.
    CowAdd,
    CowAddCow,
    Any,
    Sub,
    Div,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    Not,
    Binary,
    Clone,
    Copy,
    Debug,
    Deref,
    DerefMut,
    Display,
    Error,
    FromStr,
    Future,
    PartialEq,
    /// `Rc`'s `PartialEq` of what is `Eq`.
    PartialEqIdentity,
    /// `Rc`'s `PartialEq` selected from the handed `Eq` fact.
    PartialEqAdaptive,
    PartialOrd,
    Ord,
    Hash,
    Hasher,
    BuildHasher,
    Index,
    IndexMut,
    Mul,
    Neg,
    Octal,
    Rem,
    LowerExp,
    LowerHex,
    UpperExp,
    UpperHex,
    Pointer,
    Default,
    FmtWrite,
    IoWrite,
    IoRead,
    BufRead,
    Seek,
    AsRef,
    Borrow,
    AsMut,
    BorrowMut,
    ToString,
    Termination,
    SliceIndex,
    IntoIterator,
    From,
    TryFrom,
    Into,
    TryInto,
    FromIterator,
    Try,
    FromResidual,
    Residual,
    ToOwned,
    Sum,
    Product,
    Extend,
    RangeBounds,
}

impl TraitRecordMember {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Add => "Add",
            Self::CowAdd => "CowAdd",
            Self::CowAddCow => "CowAddCow",
            Self::Any => "Any",
            Self::Sub => "Sub",
            Self::Div => "Div",
            Self::BitAnd => "BitAnd",
            Self::BitOr => "BitOr",
            Self::BitXor => "BitXor",
            Self::Shl => "Shl",
            Self::Shr => "Shr",
            Self::Not => "Not",
            Self::Binary => "Binary",
            Self::Clone => "Clone",
            Self::Copy => "Copy",
            Self::Debug => "Debug",
            Self::Deref => "Deref",
            Self::DerefMut => "DerefMut",
            Self::Display => "Display",
            Self::Error => "Error",
            Self::FromStr => "FromStr",
            Self::Future => "Future",
            Self::PartialEq => "PartialEq",
            Self::PartialEqIdentity => "PartialEqIdentity",
            Self::PartialEqAdaptive => "PartialEqAdaptive",
            Self::PartialOrd => "PartialOrd",
            Self::Ord => "Ord",
            Self::Hash => "Hash",
            Self::Hasher => "Hasher",
            Self::BuildHasher => "BuildHasher",
            Self::Index => "Index",
            Self::IndexMut => "IndexMut",
            Self::Mul => "Mul",
            Self::Neg => "Neg",
            Self::Octal => "Octal",
            Self::Rem => "Rem",
            Self::LowerExp => "LowerExp",
            Self::LowerHex => "LowerHex",
            Self::UpperExp => "UpperExp",
            Self::UpperHex => "UpperHex",
            Self::Pointer => "Pointer",
            Self::Default => "Default",
            Self::FmtWrite => "FmtWrite",
            Self::IoWrite => "IoWrite",
            Self::IoRead => "IoRead",
            Self::BufRead => "BufRead",
            Self::Seek => "Seek",
            Self::AsRef => "AsRef",
            Self::Borrow => "Borrow",
            Self::AsMut => "AsMut",
            Self::BorrowMut => "BorrowMut",
            Self::ToString => "ToString",
            Self::Termination => "Termination",
            Self::SliceIndex => "SliceIndex",
            Self::IntoIterator => "IntoIterator",
            Self::From => "From",
            Self::TryFrom => "TryFrom",
            Self::Into => "Into",
            Self::TryInto => "TryInto",
            Self::FromIterator => "FromIterator",
            Self::Try => "Try",
            Self::FromResidual => "FromResidual",
            Self::Residual => "Residual",
            Self::ToOwned => "ToOwned",
            Self::Sum => "Sum",
            Self::Product => "Product",
            Self::Extend => "Extend",
            Self::RangeBounds => "RangeBounds",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TraitMethod {
    Add,
    AsMut,
    AsRef,
    Borrow,
    BorrowMut,
    AddAssign,
    SubAssign,
    MulAssign,
    DivAssign,
    RemAssign,
    BitAndAssign,
    BitOrAssign,
    BitXorAssign,
    ShlAssign,
    ShrAssign,
    Not,
    Clone,
    CloneFrom,
    Cmp,
    Default,
    Deref,
    DerefMut,
    TryFrom,
    TryInto,
    Source,
    WriteStr,
    WriteChar,
    WriteFmt,
    Write,
    WriteAll,
    WriteVectored,
    IsWriteVectored,
    WriteAllVectored,
    ReadVectored,
    IsReadVectored,
    Read,
    /// `read_buf`, which only the runtime calls: unstable, and of a cursor no program names.
    ReadBuf,
    ReadExact,
    ReadToEnd,
    ReadToString,
    FillBuf,
    Consume,
    ReadUntil,
    SkipUntil,
    ReadLine,
    Seek,
    Rewind,
    StreamPosition,
    SeekRelative,
    Flush,
    StartBound,
    EndBound,
    Eq,
    Fmt,
    From,
    FromStr,
    FromIter,
    Hash,
    Index,
    IndexMut,
    /// `SliceIndex::get` and `get_mut`: what an index reaches of a slice or text, if anything.
    SliceIndexGet,
    SliceIndexGetMut,
    Into,
    IntoIter,
    Mul,
    Neg,
    PartialCmp,
    Poll,
    Rem,
    Sub,
    Div,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    ToOwned,
    ToString,
    Report,
    /// `BuildHasher::build_hasher`: the hasher the record makes.
    BuildHasher,
    Sum,
    Product,
    Extend,
}

impl TraitMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::AsMut => "asMut",
            Self::AsRef => "asRef",
            Self::Borrow => "borrow",
            Self::BorrowMut => "borrowMut",
            Self::AddAssign => "addAssign",
            Self::SubAssign => "subAssign",
            Self::MulAssign => "mulAssign",
            Self::DivAssign => "divAssign",
            Self::RemAssign => "remAssign",
            Self::BitAndAssign => "bitandAssign",
            Self::BitOrAssign => "bitorAssign",
            Self::BitXorAssign => "bitxorAssign",
            Self::ShlAssign => "shlAssign",
            Self::ShrAssign => "shrAssign",
            Self::Not => "not",
            Self::Clone => "clone",
            Self::CloneFrom => "cloneFrom",
            Self::Cmp => "cmp",
            Self::Default => "default",
            Self::Deref => "deref",
            Self::DerefMut => "derefMut",
            Self::TryFrom => "tryFrom",
            Self::TryInto => "tryInto",
            Self::Source => "source",
            Self::WriteStr => "writeStr",
            Self::WriteChar => "writeChar",
            Self::WriteFmt => "writeFmt",
            Self::Write => "write",
            Self::WriteAll => "writeAll",
            Self::WriteVectored => "writeVectored",
            Self::IsWriteVectored => "isWriteVectored",
            Self::WriteAllVectored => "writeAllVectored",
            Self::ReadVectored => "readVectored",
            Self::IsReadVectored => "isReadVectored",
            Self::Read => "read",
            Self::ReadBuf => "readBuf",
            Self::ReadExact => "readExact",
            Self::ReadToEnd => "readToEnd",
            Self::ReadToString => "readToString",
            Self::FillBuf => "fillBuf",
            Self::Consume => "consume",
            Self::ReadUntil => "readUntil",
            Self::SkipUntil => "skipUntil",
            Self::ReadLine => "readLine",
            Self::Seek => "seek",
            Self::Rewind => "rewind",
            Self::StreamPosition => "streamPosition",
            Self::SeekRelative => "seekRelative",
            Self::Flush => "flush",
            Self::StartBound => "startBound",
            Self::EndBound => "endBound",
            Self::Eq => "eq",
            Self::Fmt => "fmt",
            Self::From => "from",
            Self::FromStr => "fromStr",
            Self::FromIter => "fromIter",
            Self::Hash => "hash",
            Self::Index => "index",
            Self::IndexMut => "indexMut",
            Self::SliceIndexGet => "get",
            Self::SliceIndexGetMut => "getMut",
            Self::Into => "into",
            Self::IntoIter => "intoIter",
            Self::Mul => "mul",
            Self::Neg => "neg",
            Self::PartialCmp => "partialCmp",
            Self::Poll => "poll",
            Self::Rem => "rem",
            Self::Sub => "sub",
            Self::Div => "div",
            Self::BitAnd => "bitand",
            Self::BitOr => "bitor",
            Self::BitXor => "bitxor",
            Self::Shl => "shl",
            Self::Shr => "shr",
            Self::ToOwned => "toOwned",
            Self::ToString => "toString",
            Self::Report => "report",
            Self::BuildHasher => "buildHasher",
            Self::Sum => "sum",
            Self::Product => "product",
            Self::Extend => "extend",
        }
    }
}

impl TraitRecordMember {
    /// The record of the trait that overloads `op`. A comparison has none of its own.
    pub const fn of_binary(op: BinaryOp) -> Option<Self> {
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

    /// The record of `view`.
    pub const fn of_view(view: ViewTrait) -> Self {
        match view {
            ViewTrait::AsRef => Self::AsRef,
            ViewTrait::Borrow => Self::Borrow,
            ViewTrait::AsMut => Self::AsMut,
            ViewTrait::BorrowMut => Self::BorrowMut,
        }
    }

    pub const fn of_unary(op: UnaryOp) -> Self {
        match op {
            UnaryOp::Neg => Self::Neg,
            UnaryOp::Not => Self::Not,
        }
    }
}

impl TraitMethod {
    /// The method of the trait that overloads `op`. A comparison has none of its own.
    pub const fn of_binary(op: BinaryOp) -> Option<Self> {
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

    /// The method of the compound assignment trait of `op`.
    pub const fn of_assign(op: BinaryOp) -> Option<Self> {
        Some(match op {
            BinaryOp::Add => Self::AddAssign,
            BinaryOp::Sub => Self::SubAssign,
            BinaryOp::Mul => Self::MulAssign,
            BinaryOp::Div => Self::DivAssign,
            BinaryOp::Rem => Self::RemAssign,
            BinaryOp::BitAnd => Self::BitAndAssign,
            BinaryOp::BitOr => Self::BitOrAssign,
            BinaryOp::BitXor => Self::BitXorAssign,
            BinaryOp::Shl => Self::ShlAssign,
            BinaryOp::Shr => Self::ShrAssign,
            BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge => return None,
        })
    }

    pub const fn of_unary(op: UnaryOp) -> Self {
        match op {
            UnaryOp::Neg => Self::Neg,
            UnaryOp::Not => Self::Not,
        }
    }
}

impl TraitMethod {
    /// The member of a record of `io::Write` that a call of `method` calls.
    pub const fn of_io_written(method: IoWriteMethod) -> Self {
        match method {
            IoWriteMethod::Write => Self::Write,
            IoWriteMethod::WriteAll => Self::WriteAll,
            IoWriteMethod::WriteFmt => Self::WriteFmt,
            IoWriteMethod::Flush => Self::Flush,
            IoWriteMethod::WriteVectored => Self::WriteVectored,
            IoWriteMethod::IsWriteVectored => Self::IsWriteVectored,
            IoWriteMethod::WriteAllVectored => Self::WriteAllVectored,
        }
    }

    /// The member of a record of `io::Read` that a call of `method` calls, where a record has
    /// one: the adapters are the runtime's own.
    pub const fn of_io_read(method: IoReadMethod) -> Option<Self> {
        match method {
            IoReadMethod::Read => Some(Self::Read),
            IoReadMethod::ReadExact => Some(Self::ReadExact),
            IoReadMethod::ReadToEnd => Some(Self::ReadToEnd),
            IoReadMethod::ReadToString => Some(Self::ReadToString),
            IoReadMethod::ReadVectored => Some(Self::ReadVectored),
            IoReadMethod::IsReadVectored => Some(Self::IsReadVectored),
            IoReadMethod::Bytes
            | IoReadMethod::Chain
            | IoReadMethod::Take
            | IoReadMethod::ReadBuf
            | IoReadMethod::ReadBufExact => None,
        }
    }

    /// The member of a record of `io::BufRead` that a call of `method` calls, where a record
    /// has one.
    pub const fn of_buf_read(method: BufReadMethod) -> Option<Self> {
        match method {
            BufReadMethod::FillBuf => Some(Self::FillBuf),
            BufReadMethod::Consume => Some(Self::Consume),
            BufReadMethod::ReadUntil => Some(Self::ReadUntil),
            BufReadMethod::SkipUntil => Some(Self::SkipUntil),
            BufReadMethod::ReadLine => Some(Self::ReadLine),
            BufReadMethod::Split | BufReadMethod::Lines => None,
        }
    }

    /// The member of a record of `io::Seek` that a call of `method` calls.
    pub const fn of_seek(method: SeekMethod) -> Self {
        match method {
            SeekMethod::Seek => Self::Seek,
            SeekMethod::Rewind => Self::Rewind,
            SeekMethod::StreamPosition => Self::StreamPosition,
            SeekMethod::SeekRelative => Self::SeekRelative,
        }
    }

    /// The member of a record of `fmt::Write` that a write of `written` calls.
    pub const fn of_written(written: Written) -> Self {
        match written {
            Written::Text => Self::WriteStr,
            Written::Char => Self::WriteChar,
            Written::Arguments => Self::WriteFmt,
        }
    }

    pub const fn of_view(view: ViewTrait) -> Self {
        match view {
            ViewTrait::AsRef => Self::AsRef,
            ViewTrait::AsMut => Self::AsMut,
            ViewTrait::Borrow => Self::Borrow,
            ViewTrait::BorrowMut => Self::BorrowMut,
        }
    }
}

/// The member under which the record of a trait that extends one of the iterator traits, as
/// `itertools`'s do, holds the record of that supertrait.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IteratorSupertrait {
    Iterator,
    DoubleEnded,
    ExactSize,
}

impl IteratorSupertrait {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Iterator => "Iterator",
            Self::DoubleEnded => "DoubleEndedIterator",
            Self::ExactSize => "ExactSizeIterator",
        }
    }
}

//! Ordering values and trait record members.

use crate::ir::operator::{BinaryOp, UnaryOp};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderingMember {
    Less,
    Equal,
    Greater,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderingMethod {
    Then,
    ThenWith,
    Reverse,
    IsLt,
    IsLe,
    IsGt,
    IsGe,
    IsEq,
    IsNe,
}

impl OrderingMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            // Not `then`: a module with that export is taken for a promise when it is awaited.
            Self::Then => "then_",
            Self::ThenWith => "thenWith",
            Self::Reverse => "reverse",
            Self::IsLt => "isLt",
            Self::IsLe => "isLe",
            Self::IsGt => "isGt",
            Self::IsGe => "isGe",
            Self::IsEq => "isEq",
            Self::IsNe => "isNe",
        }
    }
}

impl OrderingMember {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Less => "Less",
            Self::Equal => "Equal",
            Self::Greater => "Greater",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TraitRecordMember {
    Add,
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
    Display,
    Error,
    FromStr,
    Future,
    PartialEq,
    PartialOrd,
    Ord,
    Hash,
    Index,
    Mul,
    Neg,
    Octal,
    Rem,
    LowerExp,
    LowerHex,
    UpperExp,
    UpperHex,
    Default,
}

impl TraitRecordMember {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Add => "Add",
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
            Self::Display => "Display",
            Self::Error => "Error",
            Self::FromStr => "FromStr",
            Self::Future => "Future",
            Self::PartialEq => "PartialEq",
            Self::PartialOrd => "PartialOrd",
            Self::Ord => "Ord",
            Self::Hash => "Hash",
            Self::Index => "Index",
            Self::Mul => "Mul",
            Self::Neg => "Neg",
            Self::Octal => "Octal",
            Self::Rem => "Rem",
            Self::LowerExp => "LowerExp",
            Self::LowerHex => "LowerHex",
            Self::UpperExp => "UpperExp",
            Self::UpperHex => "UpperHex",
            Self::Default => "Default",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TraitMethod {
    Add,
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
    Cmp,
    Default,
    Deref,
    Eq,
    Fmt,
    From,
    FromStr,
    FromIter,
    Hash,
    Index,
    IndexMut,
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
}

impl TraitMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Add => "add",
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
            Self::Cmp => "cmp",
            Self::Default => "default",
            Self::Deref => "deref",
            Self::Eq => "eq",
            Self::Fmt => "fmt",
            Self::From => "from",
            Self::FromStr => "fromStr",
            Self::FromIter => "fromIter",
            Self::Hash => "hash",
            Self::Index => "index",
            Self::IndexMut => "indexMut",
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

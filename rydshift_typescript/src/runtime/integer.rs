//! Integer runtime member names.

use rydshift_ir::operator::{BinaryOp, Overflow};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IntField {
    Maximum,
}

impl IntField {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Maximum => "MAX",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IntMethod {
    Add,
    WrappingAdd,
    Sub,
    WrappingSub,
    Mul,
    WrappingMul,
    Div,
    WrappingDiv,
    Rem,
    WrappingRem,
    SaturatingAdd,
    SaturatingSub,
    SaturatingMul,
    SaturatingDiv,
    SaturatingNeg,
    Shl,
    WrappingShl,
    Shr,
    WrappingShr,
    BitAnd,
    BitOr,
    BitXor,
    Not,
    Neg,
    WrappingNeg,
    Cast,
    TryCast,
    FromStr,
    Min,
    Max,
    Clamp,
}

impl IntMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::WrappingAdd => "wrappingAdd",
            Self::Sub => "sub",
            Self::WrappingSub => "wrappingSub",
            Self::Mul => "mul",
            Self::WrappingMul => "wrappingMul",
            Self::Div => "div",
            Self::WrappingDiv => "wrappingDiv",
            Self::Rem => "rem",
            Self::WrappingRem => "wrappingRem",
            Self::SaturatingAdd => "saturatingAdd",
            Self::SaturatingSub => "saturatingSub",
            Self::SaturatingMul => "saturatingMul",
            Self::SaturatingDiv => "saturatingDiv",
            Self::SaturatingNeg => "saturatingNeg",
            Self::Shl => "shl",
            Self::WrappingShl => "wrappingShl",
            Self::Shr => "shr",
            Self::WrappingShr => "wrappingShr",
            Self::BitAnd => "bitAnd",
            Self::BitOr => "bitOr",
            Self::BitXor => "bitXor",
            Self::Not => "not",
            Self::Neg => "neg",
            Self::WrappingNeg => "wrappingNeg",
            Self::Cast => "cast",
            Self::TryCast => "tryCast",
            Self::FromStr => "fromStr",
            Self::Min => "min",
            Self::Max => "max",
            Self::Clamp => "clamp",
        }
    }

    pub const fn of_operator(op: BinaryOp, overflow: Overflow) -> Option<Self> {
        let checked = overflow.checks();
        Some(match op {
            BinaryOp::Add if checked => Self::Add,
            BinaryOp::Add => Self::WrappingAdd,
            BinaryOp::Sub if checked => Self::Sub,
            BinaryOp::Sub => Self::WrappingSub,
            BinaryOp::Mul if checked => Self::Mul,
            BinaryOp::Mul => Self::WrappingMul,
            BinaryOp::Div => Self::Div,
            BinaryOp::Rem => Self::Rem,
            BinaryOp::Shl if checked => Self::Shl,
            BinaryOp::Shl => Self::WrappingShl,
            BinaryOp::Shr if checked => Self::Shr,
            BinaryOp::Shr => Self::WrappingShr,
            BinaryOp::BitAnd => Self::BitAnd,
            BinaryOp::BitOr => Self::BitOr,
            BinaryOp::BitXor => Self::BitXor,
            BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge => return None,
        })
    }
}

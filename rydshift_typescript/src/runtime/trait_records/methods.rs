//! The method of a record that each operator and method of the standard library calls.

use rydshift_ir::operator::{BinaryOp, UnaryOp};
use rydshift_ir::std_item::fmt::Written;
use rydshift_ir::std_item::io::{BufReadMethod, IoReadMethod, IoWriteMethod, SeekMethod};
use rydshift_ir::std_item::traits::ViewTrait;

use super::TraitMethod;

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

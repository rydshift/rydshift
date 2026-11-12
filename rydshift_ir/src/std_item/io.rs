//! Errors of `core::io` and `alloc::io`, and the process's standard streams.

use super::StdType;
use super::io_buffered::BufferedFunction;
use crate::types::{IntType, Type};

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum IoFunction {
    New,
    Other,
    Kind,
    GetRef,
    IntoInner,
    /// `io::stdout` or `io::stderr`: a handle of the stream.
    Stream(IoStream),
    /// `Stdout::lock` or `Stderr::lock`: the stream's reentrant lock, held until it is dropped.
    Lock(IoStream),
    /// A method of `io::Write` on a handle of a stream or its lock, which the resolver tells
    /// from the writer's type.
    Write(IoStream, IoWriteMethod),
    /// `Cursor::new` and what reads and changes the cursor's place and what it holds.
    CursorNew,
    CursorPosition,
    CursorSetPosition,
    CursorGetRef,
    CursorGetMut,
    CursorIntoInner,
    /// `io::empty`, `io::repeat` and `io::sink`: a reader of nothing, of one byte forever, and a
    /// writer that keeps nothing.
    Empty,
    Repeat,
    Sink,
    /// `io::copy`: every byte a reader gives written to a writer, and their count.
    Copy,
    /// `io::read_to_string`: every byte a reader gives, as a string where it is UTF-8.
    ReadToString,
    /// `Read::by_ref` and `Write::by_ref`: the `&mut` they are called on.
    ByRef,
    /// What reads and changes a `Take`'s limit and what it holds.
    TakeLimit,
    TakePosition,
    TakeSetLimit,
    TakeGetRef,
    TakeGetMut,
    TakeIntoInner,
    /// What a `Chain` holds, as a pair.
    ChainGetRef,
    ChainGetMut,
    ChainIntoInner,
    /// A function of buffered io.
    Buffered(BufferedFunction),
}

/// A standard stream of the process.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IoStream {
    /// Standard output, behind its line buffer.
    Out,
    /// Standard error, unbuffered.
    Err,
}

/// A method of `io::Write`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum IoWriteMethod {
    /// `write`: as many of a slice's bytes as the writer takes, and their count.
    Write,
    /// `write_fmt`: formatted arguments, each piece written as the formatter writes it.
    WriteFmt,
    /// `write_all`: every byte of a slice.
    WriteAll,
    /// `flush`: what the stream's buffer holds.
    Flush,
}

impl IoWriteMethod {
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::io::write::Write::write" | "std::io::Write::write" => Self::Write,
            "core::io::write::Write::write_fmt" | "std::io::Write::write_fmt" => Self::WriteFmt,
            "core::io::write::Write::write_all" | "std::io::Write::write_all" => Self::WriteAll,
            "core::io::write::Write::flush" | "std::io::Write::flush" => Self::Flush,
            _ => return None,
        })
    }
}

impl IoStream {
    /// The stream a handle or lock of type `ty` writes to.
    pub fn of_writer(ty: StdType) -> Option<Self> {
        if matches!(ty, StdType::Stdout | StdType::StdoutLock) {
            Some(Self::Out)
        } else if matches!(ty, StdType::Stderr | StdType::StderrLock) {
            Some(Self::Err)
        } else {
            None
        }
    }
}

impl IoFunction {
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "alloc::io::error::new"
            | "alloc::io::error::Error::new"
            | "core::io::error::Error::new"
            | "alloc::io::error::<impl std::io::Error>::new" => Self::New,
            "alloc::io::error::other"
            | "alloc::io::error::Error::other"
            | "core::io::error::Error::other"
            | "alloc::io::error::<impl std::io::Error>::other" => Self::Other,
            "core::io::error::Error::kind" => Self::Kind,
            "core::io::error::Error::get_ref" => Self::GetRef,
            "alloc::io::error::into_inner"
            | "alloc::io::error::Error::into_inner"
            | "core::io::error::Error::into_inner"
            | "alloc::io::error::<impl std::io::Error>::into_inner" => Self::IntoInner,
            "std::io::stdio::stdout" => Self::Stream(IoStream::Out),
            "std::io::stdio::stderr" => Self::Stream(IoStream::Err),
            "std::io::stdio::Stdout::lock" => Self::Lock(IoStream::Out),
            "std::io::stdio::Stderr::lock" => Self::Lock(IoStream::Err),
            "core::io::cursor::Cursor::new" => Self::CursorNew,
            "core::io::cursor::Cursor::position" => Self::CursorPosition,
            "core::io::cursor::Cursor::set_position" => Self::CursorSetPosition,
            "core::io::cursor::Cursor::get_ref" => Self::CursorGetRef,
            "core::io::cursor::Cursor::get_mut" => Self::CursorGetMut,
            "core::io::cursor::Cursor::into_inner" => Self::CursorIntoInner,
            "core::io::util::empty" => Self::Empty,
            "core::io::util::repeat" => Self::Repeat,
            "core::io::util::sink" => Self::Sink,
            "alloc::io::copy::copy" => Self::Copy,
            "alloc::io::read::read_to_string" => Self::ReadToString,
            "alloc::io::read::Read::by_ref"
            | "std::io::Read::by_ref"
            | "core::io::write::Write::by_ref"
            | "std::io::Write::by_ref" => Self::ByRef,
            "core::io::util::Take::limit" => Self::TakeLimit,
            "core::io::util::Take::position" => Self::TakePosition,
            "core::io::util::Take::set_limit" => Self::TakeSetLimit,
            "core::io::util::Take::get_ref" => Self::TakeGetRef,
            "core::io::util::Take::get_mut" => Self::TakeGetMut,
            "core::io::util::Take::into_inner" => Self::TakeIntoInner,
            "core::io::util::Chain::get_ref" => Self::ChainGetRef,
            "core::io::util::Chain::get_mut" => Self::ChainGetMut,
            "core::io::util::Chain::into_inner" => Self::ChainIntoInner,
            _ => return BufferedFunction::parse(path).map(Self::Buffered),
        })
    }
}

/// A method of `io::Read`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum IoReadMethod {
    /// `read`: as many bytes as the reader gives into a slice, and their count.
    Read,
    /// `read_exact`: bytes enough to fill a slice, or an `UnexpectedEof`.
    ReadExact,
    /// `read_to_end`: every byte left, appended to a vector.
    ReadToEnd,
    /// `read_to_string`: every byte left, appended to a string where it is UTF-8.
    ReadToString,
    /// `bytes`, `chain` and `take`: the reader in an adapter of the library's.
    Bytes,
    Chain,
    Take,
}

/// A method of `io::BufRead`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum BufReadMethod {
    FillBuf,
    Consume,
    ReadUntil,
    SkipUntil,
    ReadLine,
    Split,
    Lines,
}

/// A method of `io::Seek`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum SeekMethod {
    Seek,
    Rewind,
    StreamPosition,
    SeekRelative,
}

impl IoReadMethod {
    pub fn parse(path: &str) -> Option<Self> {
        let name = path
            .strip_prefix("alloc::io::read::Read::")
            .or_else(|| path.strip_prefix("std::io::Read::"))?;
        Some(match name {
            "read" => Self::Read,
            "read_exact" => Self::ReadExact,
            "read_to_end" => Self::ReadToEnd,
            "read_to_string" => Self::ReadToString,
            "bytes" => Self::Bytes,
            "chain" => Self::Chain,
            "take" => Self::Take,
            _ => return None,
        })
    }
}

impl BufReadMethod {
    pub fn parse(path: &str) -> Option<Self> {
        let name = path
            .strip_prefix("alloc::io::buf_read::BufRead::")
            .or_else(|| path.strip_prefix("std::io::BufRead::"))?;
        Some(match name {
            "fill_buf" => Self::FillBuf,
            "consume" => Self::Consume,
            "read_until" => Self::ReadUntil,
            "skip_until" => Self::SkipUntil,
            "read_line" => Self::ReadLine,
            "split" => Self::Split,
            "lines" => Self::Lines,
            _ => return None,
        })
    }
}

impl SeekMethod {
    pub fn parse(path: &str) -> Option<Self> {
        let name = path
            .strip_prefix("core::io::seek::Seek::")
            .or_else(|| path.strip_prefix("std::io::Seek::"))?;
        Some(match name {
            "seek" => Self::Seek,
            "rewind" => Self::Rewind,
            "stream_position" => Self::StreamPosition,
            "seek_relative" => Self::SeekRelative,
            _ => return None,
        })
    }
}

/// How `io::copy` copies, as Rust's specializations decide by the reader's and the writer's types:
/// a reader held in memory writes itself whole, a vector of bytes has an unbuffered reader read
/// to its end into it, and any other pair goes through a buffer of `DEFAULT_BUF_SIZE` bytes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CopyStrategy {
    /// The reader is a `&[u8]`.
    FromSlice,
    /// The writer is a `Vec<u8>`.
    ToVec,
    StackBuffer,
}

impl CopyStrategy {
    /// The strategy of `io::copy::<R, W>`, of `reader`, `R`, and `writer`, `W`.
    pub fn of(reader: &Type, writer: &Type) -> Self {
        let bytes = |ty: &Type| *ty == Type::Int(IntType::U8);
        let slice_reader = matches!(
            reader,
            Type::Reference { mutable: false, pointee }
                if matches!(&**pointee, Type::Slice(element) if bytes(element))
        );
        let vec_writer =
            matches!(writer, Type::Std(StdType::Vec, elements) if elements.first().is_some_and(bytes));
        if slice_reader {
            Self::FromSlice
        } else if vec_writer {
            Self::ToVec
        } else {
            Self::StackBuffer
        }
    }
}

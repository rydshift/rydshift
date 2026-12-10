//! Errors of `core::io` and `alloc::io`, and the process's standard streams.

use super::StdType;
use super::borrowed_buf::BorrowedBufFunction;
use super::io_buffered::BufferedFunction;
use super::io_slices::IoSliceFunction;
use crate::types::{IntType, Type};

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum IoFunction {
    New,
    Other,
    Kind,
    GetRef,
    /// `Error::get_mut`: the custom error, which a mutable borrow of changes in place.
    GetMut,
    IntoInner,
    /// `Error::raw_os_error`, `from_raw_os_error` and `last_os_error`: an operating system's code.
    RawOsError,
    FromRawOsError,
    LastOsError,
    /// `io::stdout` or `io::stderr`: a handle of the stream.
    Stream(IoStream),
    /// `Stdout::lock` or `Stderr::lock`: the stream's reentrant lock, held until it is dropped.
    Lock(IoStream),
    /// `io::stdin`, `Stdin::lock`, `Stdin::read_line` and `Stdin::lines`: a handle of standard
    /// input, its lock, a line of it read and its lines.
    Stdin,
    StdinLock,
    StdinReadLine,
    StdinLines,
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
    /// A function of the buffers of vectored io.
    Slices(IoSliceFunction),
    /// A method of a buffer filled from its start, or of what fills it.
    Borrowed(BorrowedBufFunction),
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
    /// `write_vectored`: as many bytes of a run of buffers as the writer takes, and their count.
    WriteVectored,
    /// `is_write_vectored`: whether the writer writes a run of buffers at once.
    IsWriteVectored,
    /// `write_all_vectored`: every byte of a run of buffers, which it moves past what it wrote.
    WriteAllVectored,
}

impl IoWriteMethod {
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::io::write::Write::write" | "std::io::Write::write" => Self::Write,
            "core::io::write::Write::write_fmt" | "std::io::Write::write_fmt" => Self::WriteFmt,
            "core::io::write::Write::write_all" | "std::io::Write::write_all" => Self::WriteAll,
            "core::io::write::Write::flush" | "std::io::Write::flush" => Self::Flush,
            "core::io::write::Write::write_vectored" | "std::io::Write::write_vectored" => {
                Self::WriteVectored
            }
            "core::io::write::Write::is_write_vectored" | "std::io::Write::is_write_vectored" => {
                Self::IsWriteVectored
            }
            "core::io::write::Write::write_all_vectored" | "std::io::Write::write_all_vectored" => {
                Self::WriteAllVectored
            }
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
            "core::io::error::Error::raw_os_error" => Self::RawOsError,
            "core::io::error::Error::from_raw_os_error" => Self::FromRawOsError,
            "core::io::error::Error::last_os_error" => Self::LastOsError,
            "core::io::error::Error::get_ref" => Self::GetRef,
            "core::io::error::Error::get_mut" => Self::GetMut,
            "alloc::io::error::into_inner"
            | "alloc::io::error::Error::into_inner"
            | "core::io::error::Error::into_inner"
            | "alloc::io::error::<impl std::io::Error>::into_inner" => Self::IntoInner,
            "std::io::stdio::stdout" => Self::Stream(IoStream::Out),
            "std::io::stdio::stderr" => Self::Stream(IoStream::Err),
            "std::io::stdio::Stdout::lock" => Self::Lock(IoStream::Out),
            "std::io::stdio::Stderr::lock" => Self::Lock(IoStream::Err),
            "std::io::stdio::stdin" => Self::Stdin,
            "std::io::stdio::Stdin::lock" => Self::StdinLock,
            "std::io::stdio::Stdin::read_line" => Self::StdinReadLine,
            "std::io::stdio::Stdin::lines" => Self::StdinLines,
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
            _ => {
                return BufferedFunction::parse(path)
                    .map(Self::Buffered)
                    .or_else(|| IoSliceFunction::parse(path).map(Self::Slices))
                    .or_else(|| BorrowedBufFunction::parse(path).map(Self::Borrowed));
            }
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
    /// `read_vectored`: as many bytes as the reader gives into a run of buffers, and their count.
    ReadVectored,
    /// `is_read_vectored`: whether the reader reads into a run of buffers at once.
    IsReadVectored,
    /// `read_buf`: as many bytes as the reader gives into what a cursor has not filled.
    ReadBuf,
    /// `read_buf_exact`: bytes enough to fill what a cursor has not, or an `UnexpectedEof`.
    ReadBufExact,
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
            "read_vectored" => Self::ReadVectored,
            "is_read_vectored" => Self::IsReadVectored,
            "read_buf" => Self::ReadBuf,
            "read_buf_exact" => Self::ReadBufExact,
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

/// How `io::copy` reads, by the reader's type, as Rust's `BufferedReaderSpec` specializes it
/// (`alloc/src/io/copy/generic.rs`): a reader held in memory, whose priority is the greatest, a
/// `BufReader`, whose priority is its capacity, and any other, whose priority is none.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CopyReader {
    Unbuffered,
    /// A `&[u8]`, written whole.
    Slice,
    /// A `VecDeque<u8>`, written whole as its two runs by `write_all_vectored`.
    Deque,
    /// A `BufReader`, which copies through its buffer.
    Buffered,
}

/// How `io::copy` writes, by the writer's type, as `BufferedWriterSpec` specializes it: a vector of
/// bytes, whose priority is its spare room and which reads to its end, a `BufWriter`, whose
/// priority is its capacity and which reads into its spare room, and any other, whose priority is
/// none and which copies through a buffer of `DEFAULT_BUF_SIZE` bytes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CopyWriter {
    Unbuffered,
    Vec,
    Buffered,
}

/// Whether `ty` is `u8`.
fn byte(ty: &Type) -> bool {
    *ty == Type::Int(IntType::U8)
}

impl CopyReader {
    /// How `io::copy::<R, W>` reads, of `reader`, `R`.
    pub fn of(reader: &Type) -> Self {
        match reader {
            Type::Reference {
                mutable: false,
                pointee,
            } if matches!(&**pointee, Type::Slice(element) if byte(element)) => Self::Slice,
            Type::Std(StdType::VecDeque, elements) if elements.first().is_some_and(byte) => {
                Self::Deque
            }
            Type::Std(StdType::BufReader, _) => Self::Buffered,
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. } => Self::Unbuffered,
        }
    }
}

impl CopyWriter {
    /// How `io::copy::<R, W>` writes, of `writer`, `W`.
    pub fn of(writer: &Type) -> Self {
        match writer {
            Type::Std(StdType::Vec, elements) if elements.first().is_some_and(byte) => Self::Vec,
            Type::Std(StdType::BufWriter, _) => Self::Buffered,
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. } => Self::Unbuffered,
        }
    }
}

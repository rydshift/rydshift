//! Errors of `core::io` and `alloc::io`, and the process's standard streams.

use super::StdType;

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
            _ => return None,
        })
    }
}

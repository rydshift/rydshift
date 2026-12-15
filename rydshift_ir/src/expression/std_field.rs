//! The fields of the standard library's structs a program reads or writes by name.

use crate::std_item::StdType;
use crate::std_item::process::ProcessType;
use crate::types::{IntType, Type, Tys};

#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
pub enum StdField {
    RangeStart,
    RangeEnd,
    /// `cmp::Reverse`'s one field.
    ReverseValue,
    /// `num::Wrapping`'s one field.
    WrappingValue,
    /// `num::Saturating`'s one field.
    SaturatingValue,
    /// What a `MaybeUninit` holds, once it is written.
    MaybeUninitValue,
    /// `panic::AssertUnwindSafe`'s one field.
    AssertUnwindSafeValue,
    /// `mpsc::SendError`'s one field, what the failed send was handed.
    SendErrorValue,
    /// `process::Output`'s fields: the status, then what the child wrote to each stream.
    OutputStatus,
    OutputStdout,
    OutputStderr,
    /// `process::Child`'s public fields: the pipe to its standard input, and those from its
    /// standard output and error.
    ChildStdin,
    ChildStdout,
    ChildStderr,
    /// What a `Cell`, a `RefCell`, a `Mutex` or an `RwLock` holds, read without a borrow or the
    /// lock: only where the driver measures it, as `size_of_val` does.
    CellValue,
    /// What a `ManuallyDrop` or an `UnsafeCell` holds, which each back end holds as that value.
    TransparentValue,
    /// The stream a `BufReader` or a `BufWriter` reads or writes through, or a `LineWriter`'s
    /// `BufWriter`.
    StreamInner,
}

impl StdField {
    /// The public field of the struct `held` of `std::process` at `index`, in the order it
    /// declares them: a `Child` holds its process first.
    pub const fn of_process(held: ProcessType, index: usize) -> Option<Self> {
        match (held, index) {
            (ProcessType::Output, 0) => Some(Self::OutputStatus),
            (ProcessType::Output, 1) => Some(Self::OutputStdout),
            (ProcessType::Output, 2) => Some(Self::OutputStderr),
            (ProcessType::Child, 1) => Some(Self::ChildStdin),
            (ProcessType::Child, 2) => Some(Self::ChildStdout),
            (ProcessType::Child, 3) => Some(Self::ChildStderr),
            (
                ProcessType::Output
                | ProcessType::Child
                | ProcessType::Command
                | ProcessType::Stdio
                | ProcessType::ExitStatus
                | ProcessType::ChildStdin
                | ProcessType::ChildStdout
                | ProcessType::ChildStderr
                | ProcessType::PipeReader
                | ProcessType::PipeWriter
                | ProcessType::OwnedFd
                | ProcessType::BorrowedFd,
                _,
            ) => None,
        }
    }

    /// The public fields of the struct `held` of `std::process`.
    pub const fn process_fields(held: ProcessType) -> &'static [Self] {
        match held {
            ProcessType::Output => &[Self::OutputStatus, Self::OutputStdout, Self::OutputStderr],
            ProcessType::Child => &[Self::ChildStdin, Self::ChildStdout, Self::ChildStderr],
            ProcessType::Command
            | ProcessType::Stdio
            | ProcessType::ExitStatus
            | ProcessType::ChildStdin
            | ProcessType::ChildStdout
            | ProcessType::ChildStderr
            | ProcessType::PipeReader
            | ProcessType::PipeWriter
            | ProcessType::OwnedFd
            | ProcessType::BorrowedFd => &[],
        }
    }

    /// The type of a field of a struct of `std::process`, which no argument says; none for a
    /// field of another struct.
    pub fn process_type(self) -> Option<Type> {
        let process = |held| Type::Std(StdType::Process(held), Tys::new(Vec::new()));
        let piped = |held| Some(Type::Std(StdType::Option, Tys::new(vec![process(held)])));
        match self {
            Self::OutputStatus => Some(process(ProcessType::ExitStatus)),
            Self::OutputStdout | Self::OutputStderr => Some(Type::Std(
                StdType::Vec,
                Tys::new(vec![Type::Int(IntType::U8)]),
            )),
            Self::ChildStdin => piped(ProcessType::ChildStdin),
            Self::ChildStdout => piped(ProcessType::ChildStdout),
            Self::ChildStderr => piped(ProcessType::ChildStderr),
            Self::RangeStart
            | Self::RangeEnd
            | Self::ReverseValue
            | Self::WrappingValue
            | Self::MaybeUninitValue
            | Self::SaturatingValue
            | Self::AssertUnwindSafeValue
            | Self::SendErrorValue
            | Self::CellValue
            | Self::TransparentValue
            | Self::StreamInner => None,
        }
    }
}

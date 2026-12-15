//! The namespaces of the records of `std::env`'s, `std::fs`'s and `std::process`'s types: their
//! errors, their values and their iterators.

use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::env::EnvType;
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::iterator_type::StdIterator;
use rydshift_ir::std_item::process::ProcessType;
use rydshift_ir::types::Type;

use super::super::super::runtime::RuntimeValue;

/// Each type of `std::env`, `std::fs` and `std::process` and the namespace of its records.
const NAMESPACES: [(StdType, RuntimeValue); 31] = [
    (StdType::Env(EnvType::VarError), RuntimeValue::VarError),
    (
        StdType::Env(EnvType::JoinPathsError),
        RuntimeValue::JoinPathsError,
    ),
    (StdType::Iterated(StdIterator::Args), RuntimeValue::EnvArgs),
    (
        StdType::Iterated(StdIterator::ArgsOs),
        RuntimeValue::EnvArgsOs,
    ),
    (StdType::Iterated(StdIterator::Vars), RuntimeValue::EnvVars),
    (
        StdType::Iterated(StdIterator::VarsOs),
        RuntimeValue::EnvVarsOs,
    ),
    (
        StdType::Iterated(StdIterator::SplitPaths),
        RuntimeValue::SplitPaths,
    ),
    (StdType::Fs(FsType::File), RuntimeValue::FsFile),
    (
        StdType::Fs(FsType::OpenOptions),
        RuntimeValue::FsOpenOptions,
    ),
    (StdType::Fs(FsType::Metadata), RuntimeValue::FsMetadata),
    (StdType::Fs(FsType::FileType), RuntimeValue::FsFileType),
    (
        StdType::Fs(FsType::Permissions),
        RuntimeValue::FsPermissions,
    ),
    (StdType::Fs(FsType::DirEntry), RuntimeValue::FsDirEntry),
    (StdType::Fs(FsType::DirBuilder), RuntimeValue::FsDirBuilder),
    (StdType::Fs(FsType::FileTimes), RuntimeValue::FsFileTimes),
    (
        StdType::Fs(FsType::TryLockError),
        RuntimeValue::FsTryLockError,
    ),
    (
        StdType::Iterated(StdIterator::ReadDir),
        RuntimeValue::FsReadDir,
    ),
    (
        StdType::Process(ProcessType::Command),
        RuntimeValue::ProcessCommand,
    ),
    (
        StdType::Process(ProcessType::Stdio),
        RuntimeValue::ProcessStdio,
    ),
    (
        StdType::Process(ProcessType::ExitStatus),
        RuntimeValue::ProcessExitStatus,
    ),
    (
        StdType::Process(ProcessType::Output),
        RuntimeValue::ProcessOutput,
    ),
    (
        StdType::Process(ProcessType::Child),
        RuntimeValue::ProcessChild,
    ),
    (
        StdType::Process(ProcessType::ChildStdin),
        RuntimeValue::ProcessChildStdin,
    ),
    (
        StdType::Process(ProcessType::PipeReader),
        RuntimeValue::PipeReader,
    ),
    (
        StdType::Process(ProcessType::PipeWriter),
        RuntimeValue::PipeWriter,
    ),
    (
        StdType::Process(ProcessType::OwnedFd),
        RuntimeValue::OwnedFd,
    ),
    (
        StdType::Process(ProcessType::BorrowedFd),
        RuntimeValue::BorrowedFd,
    ),
    (
        StdType::Iterated(StdIterator::CommandArgs),
        RuntimeValue::ProcessCommandArgs,
    ),
    (
        StdType::Iterated(StdIterator::CommandEnvs),
        RuntimeValue::ProcessCommandEnvs,
    ),
    (
        StdType::Process(ProcessType::ChildStdout),
        RuntimeValue::ProcessChildStdout,
    ),
    (
        StdType::Process(ProcessType::ChildStderr),
        RuntimeValue::ProcessChildStderr,
    ),
];

/// The namespace of the records of a type of `std::env`, `std::fs` or `std::process`.
pub(crate) fn env_namespace(ty: &Type) -> Option<RuntimeValue> {
    let Type::Std(standard, _) = ty.peel_references() else {
        return None;
    };
    NAMESPACES
        .iter()
        .find(|(held, _)| held == standard)
        .map(|(_, namespace)| *namespace)
}

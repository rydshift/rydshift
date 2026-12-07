//! The Swift types of the standard library's types of the operating system: paths and its text,
//! C strings, files, the environment's errors and a procedural macro's tokens.

use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::env::EnvType;
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::proc_macro::ProcMacroType;
use rydshift_ir::std_item::process::ProcessType;
use rydshift_ir::types::IntType;

use super::super::integer;
use crate::runtime::{CText, Runtime};
use crate::swift::Type as SwiftType;

/// Operating-system text and a path are the runtime's vector of their bytes, and what a path is
/// made of the runtime's enums and struct.
pub(super) fn path_type(path: PathType) -> SwiftType {
    match path {
        PathType::OsStr
        | PathType::OsString
        | PathType::Path
        | PathType::PathBuf
        | PathType::Display => Runtime::Vec.ty(vec![integer(IntType::U8)]),
        PathType::Component => Runtime::PathComponent.ty(Vec::new()),
        PathType::Prefix => Runtime::PathPrefix.ty(Vec::new()),
        PathType::PrefixComponent => Runtime::PrefixComponent.ty(Vec::new()),
        PathType::StripPrefixError => Runtime::StripPrefixError.ty(Vec::new()),
        PathType::NormalizeError => Runtime::NormalizeError.ty(Vec::new()),
    }
}

/// A C string is the runtime's vector of its bytes, its nul last, and an error of making one the
/// runtime's struct or enum.
pub(super) fn c_text_type(text: CStrType) -> SwiftType {
    match text {
        CStrType::CStr | CStrType::CString | CStrType::Display => {
            Runtime::Vec.ty(vec![integer(IntType::U8)])
        }
        CStrType::NulError => CText::NulError.ty(Vec::new()),
        CStrType::FromVecWithNulError => CText::FromVecWithNulError.ty(Vec::new()),
        CStrType::IntoStringError => CText::IntoStringError.ty(Vec::new()),
        CStrType::FromBytesWithNulError => CText::FromBytesWithNulError.ty(Vec::new()),
        CStrType::FromBytesUntilNulError => CText::FromBytesUntilNulError.ty(Vec::new()),
    }
}

pub(super) fn fs_type(fs: FsType) -> SwiftType {
    match fs {
        FsType::File => Runtime::FsFile.ty(Vec::new()),
        FsType::OpenOptions => Runtime::FsOpenOptions.ty(Vec::new()),
        FsType::Metadata => Runtime::FsMetadata.ty(Vec::new()),
        FsType::FileType => Runtime::FsFileType.ty(Vec::new()),
        FsType::Permissions => Runtime::FsPermissions.ty(Vec::new()),
        FsType::DirEntry => Runtime::FsDirEntry.ty(Vec::new()),
        FsType::DirBuilder => Runtime::FsDirBuilder.ty(Vec::new()),
        FsType::FileTimes => Runtime::FsFileTimes.ty(Vec::new()),
        FsType::TryLockError => Runtime::FsTryLockError.ty(Vec::new()),
    }
}

/// A command, a stream of a child, a wait status and a finished child's output are the
/// runtime's.
pub(super) fn process_type(process: ProcessType) -> SwiftType {
    match process {
        ProcessType::Command => Runtime::ProcessCommand.ty(Vec::new()),
        ProcessType::Stdio => Runtime::ProcessStdio.ty(Vec::new()),
        ProcessType::ExitStatus => Runtime::ProcessExitStatus.ty(Vec::new()),
        ProcessType::Output => Runtime::ProcessOutput.ty(Vec::new()),
    }
}

pub(super) fn env_type(env: EnvType) -> SwiftType {
    match env {
        EnvType::VarError => Runtime::VarError.ty(Vec::new()),
        EnvType::JoinPathsError => Runtime::JoinPathsError.ty(Vec::new()),
    }
}

/// A stream is the runtime's empty one, and its trees the runtime's iterator of none; a
/// `Delimiter` and a `Spacing` are their variants' names; no value of any other exists.
pub(super) fn proc_macro_type(held: ProcMacroType) -> SwiftType {
    match held {
        ProcMacroType::TokenStream => Runtime::TokenStream.ty(Vec::new()),
        ProcMacroType::TokenStreamIntoIter => {
            Runtime::Iter.ty(vec![SwiftType::named("Swift", &["Never"])])
        }
        ProcMacroType::ExpandError => Runtime::ExpandError.ty(Vec::new()),
        ProcMacroType::Delimiter | ProcMacroType::Spacing => SwiftType::named("Swift", &["String"]),
        ProcMacroType::Span
        | ProcMacroType::Group
        | ProcMacroType::Punct
        | ProcMacroType::Ident
        | ProcMacroType::Literal
        | ProcMacroType::TokenTree
        | ProcMacroType::LexError => SwiftType::named("Swift", &["Never"]),
    }
}

//! The TypeScript types of the standard library's paths, C strings, files and environment, and
//! of `proc_macro`.

use oxc_ast::ast::TSType;
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::env::EnvType;
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::proc_macro::ProcMacroType;
use rydshift_ir::std_item::process::ProcessType;
use rydshift_ir::types::{IntType, Type};

use crate::TsCodegen;
use crate::runtime::types::RuntimeType;

impl<'a> TsCodegen<'_, 'a> {
    /// Operating-system text and a path are their bytes, and what owns them the vector of them.
    pub(super) fn path_type(&self, path: PathType) -> TSType<'a> {
        match path {
            PathType::OsStr
            | PathType::OsString
            | PathType::Path
            | PathType::PathBuf
            | PathType::Display => self.js.ty_array(self.js.ty_number()),
            PathType::Component => self.runtime_type(RuntimeType::PathComponent),
            PathType::Prefix => self.runtime_type(RuntimeType::PathPrefix),
            PathType::PrefixComponent => self.runtime_type(RuntimeType::PathPrefixComponent),
            PathType::StripPrefixError => self.runtime_type(RuntimeType::StripPrefixError),
            PathType::NormalizeError => self.runtime_type(RuntimeType::NormalizeError),
        }
    }

    /// A C string is its bytes, the nul last, and an error of making one the runtime's.
    pub(super) fn c_str_type(&self, text: CStrType) -> TSType<'a> {
        match text {
            CStrType::CStr | CStrType::CString | CStrType::Display => {
                self.js.ty_array(self.js.ty_number())
            }
            CStrType::NulError => self.runtime_type(RuntimeType::NulError),
            CStrType::FromVecWithNulError => self.runtime_type(RuntimeType::FromVecWithNulError),
            CStrType::IntoStringError => self.runtime_type(RuntimeType::IntoStringError),
            // Its position as the program holds a `usize`.
            CStrType::FromBytesWithNulError => self.runtime_type_with_arguments(
                RuntimeType::FromBytesWithNulError,
                vec![self.compile_type(&Type::Int(IntType::Usize))],
            ),
            CStrType::FromBytesUntilNulError => {
                self.runtime_type(RuntimeType::FromBytesUntilNulError)
            }
        }
    }

    pub(super) fn fs_type(&self, fs: FsType) -> TSType<'a> {
        self.runtime_type(match fs {
            FsType::File => RuntimeType::FsFile,
            FsType::OpenOptions => RuntimeType::FsOpenOptions,
            FsType::Metadata => RuntimeType::FsMetadata,
            FsType::FileType => RuntimeType::FsFileType,
            FsType::Permissions => RuntimeType::FsPermissions,
            FsType::DirEntry => RuntimeType::FsDirEntry,
            FsType::DirBuilder => RuntimeType::FsDirBuilder,
            FsType::FileTimes => RuntimeType::FsFileTimes,
            FsType::TryLockError => RuntimeType::FsTryLockError,
        })
    }

    pub(super) fn process_type(&self, process: ProcessType) -> TSType<'a> {
        self.runtime_type(match process {
            ProcessType::Command => RuntimeType::ProcessCommand,
            ProcessType::Stdio => RuntimeType::ProcessStdio,
            ProcessType::ExitStatus => RuntimeType::ProcessExitStatus,
            ProcessType::Output => RuntimeType::ProcessOutput,
            ProcessType::Child => RuntimeType::ProcessChild,
            // Each is the descriptor it holds, as a file is.
            ProcessType::ChildStdin
            | ProcessType::ChildStdout
            | ProcessType::ChildStderr
            | ProcessType::PipeReader
            | ProcessType::PipeWriter
            | ProcessType::OwnedFd
            | ProcessType::BorrowedFd => RuntimeType::FsFile,
        })
    }

    pub(super) fn env_type(&self, env: EnvType) -> TSType<'a> {
        self.runtime_type(match env {
            EnvType::VarError => RuntimeType::VarError,
            EnvType::JoinPathsError => RuntimeType::JoinPathsError,
        })
    }

    /// A stream is the runtime's empty one, and its trees the runtime's iterator of none; a
    /// `Delimiter` and a `Spacing` are their variants' names; no value of any other exists.
    pub(super) fn proc_macro_type(&self, held: ProcMacroType, ty: &Type) -> TSType<'a> {
        match held {
            ProcMacroType::TokenStream => self.runtime_type(RuntimeType::TokenStream),
            ProcMacroType::TokenStreamIntoIter => self.iterator_type(ty),
            ProcMacroType::ExpandError => self.runtime_type(RuntimeType::ExpandError),
            ProcMacroType::Delimiter | ProcMacroType::Spacing => self.js.ty_string(),
            ProcMacroType::Span
            | ProcMacroType::Group
            | ProcMacroType::Punct
            | ProcMacroType::Ident
            | ProcMacroType::Literal
            | ProcMacroType::TokenTree
            | ProcMacroType::LexError => self.js.ty_never(),
        }
    }
}

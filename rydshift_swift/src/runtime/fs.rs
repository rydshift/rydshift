//! The runtime's filesystem: its functions and the types of `std::fs` (`fs/`).

/// A declaration of the runtime's filesystem.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum FsName {
    /// The functions of `std::fs`.
    Fs,
    File,
    OpenOptions,
    Metadata,
    FileType,
    Permissions,
    DirEntry,
    ReadDir,
    DirBuilder,
    FileTimes,
    TryLockError,
}

impl FsName {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            FsName::Fs => "Fs",
            FsName::File => "FsFile",
            FsName::OpenOptions => "FsOpenOptions",
            FsName::Metadata => "FsMetadata",
            FsName::FileType => "FsFileType",
            FsName::Permissions => "FsPermissions",
            FsName::DirEntry => "FsDirEntry",
            FsName::ReadDir => "FsReadDir",
            FsName::DirBuilder => "FsDirBuilder",
            FsName::FileTimes => "FsFileTimes",
            FsName::TryLockError => "FsTryLockError",
        }
    }
}

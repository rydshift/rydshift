//! `std::fs`: the file system as Rust's Unix library reaches it, the types it gives, a file's
//! handle among them, and `Path`'s methods that ask the file system. Its iterator, `ReadDir`, is
//! an `IteratorType`.

/// A type of `std::fs` other than its iterator.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum FsType {
    /// `fs::File`: an open file's descriptor, closed as it drops.
    File,
    OpenOptions,
    Metadata,
    FileType,
    Permissions,
    DirEntry,
    DirBuilder,
    FileTimes,
    TryLockError,
}

impl FsType {
    /// The type a definition path names.
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "std::fs::File" => Self::File,
            "std::fs::OpenOptions" => Self::OpenOptions,
            "std::fs::Metadata" => Self::Metadata,
            "std::fs::FileType" => Self::FileType,
            "std::fs::Permissions" => Self::Permissions,
            "std::fs::DirEntry" => Self::DirEntry,
            "std::fs::DirBuilder" => Self::DirBuilder,
            "std::fs::FileTimes" => Self::FileTimes,
            "std::fs::TryLockError" => Self::TryLockError,
            _ => return None,
        })
    }
}

/// What a function views as text or bytes by the `AsRef` it is bound by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Viewed {
    /// A path, by `AsRef<Path>`.
    Path,
    /// Contents, by `AsRef<[u8]>`.
    Bytes,
}

parsed_items! {
    /// A function of `std::fs`, a method of one of its types, or one of `Path`'s that asks the
    /// file system.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum FsFunction {
        Read = "std::fs::read",
        ReadToString = "std::fs::read_to_string",
        Write = "std::fs::write",
        SetTimes = "std::fs::set_times",
        SetTimesNofollow = "std::fs::set_times_nofollow",
        RemoveFile = "std::fs::remove_file",
        Metadata = "std::fs::metadata",
        SymlinkMetadata = "std::fs::symlink_metadata",
        Rename = "std::fs::rename",
        RenameNoreplace = "std::fs::rename_noreplace",
        Copy = "std::fs::copy",
        HardLink = "std::fs::hard_link",
        SoftLink = "std::fs::soft_link",
        Symlink = "std::os::unix::fs::symlink",
        Chown = "std::os::unix::fs::chown",
        Lchown = "std::os::unix::fs::lchown",
        ReadLink = "std::fs::read_link",
        Canonicalize = "std::fs::canonicalize",
        CreateDir = "std::fs::create_dir",
        CreateDirAll = "std::fs::create_dir_all",
        RemoveDir = "std::fs::remove_dir",
        RemoveDirAll = "std::fs::remove_dir_all",
        ReadDir = "std::fs::read_dir",
        SetPermissions = "std::fs::set_permissions",
        SetPermissionsNofollow = "std::fs::set_permissions_nofollow",
        Exists = "std::fs::exists",
        FileOpen = "std::fs::File::open",
        FileOpenBuffered = "std::fs::File::open_buffered",
        FileCreate = "std::fs::File::create",
        FileCreateBuffered = "std::fs::File::create_buffered",
        FileCreateNew = "std::fs::File::create_new",
        FileOptions = "std::fs::File::options",
        FileSyncAll = "std::fs::File::sync_all",
        FileSyncData = "std::fs::File::sync_data",
        FileLock = "std::fs::File::lock",
        FileLockShared = "std::fs::File::lock_shared",
        FileTryLock = "std::fs::File::try_lock",
        FileTryLockShared = "std::fs::File::try_lock_shared",
        FileUnlock = "std::fs::File::unlock",
        FileSetLen = "std::fs::File::set_len",
        FileMetadata = "std::fs::File::metadata",
        FileTryClone = "std::fs::File::try_clone",
        FileSetPermissions = "std::fs::File::set_permissions",
        FileSetTimes = "std::fs::File::set_times",
        FileSetModified = "std::fs::File::set_modified",
        OpenOptionsNew = "std::fs::OpenOptions::new",
        OpenOptionsRead = "std::fs::OpenOptions::read",
        OpenOptionsWrite = "std::fs::OpenOptions::write",
        OpenOptionsAppend = "std::fs::OpenOptions::append",
        OpenOptionsTruncate = "std::fs::OpenOptions::truncate",
        OpenOptionsCreate = "std::fs::OpenOptions::create",
        OpenOptionsCreateNew = "std::fs::OpenOptions::create_new",
        OpenOptionsOpen = "std::fs::OpenOptions::open",
        OpenOptionsMode = "std::os::unix::fs::OpenOptionsExt::mode",
        OpenOptionsCustomFlags = "std::os::unix::fs::OpenOptionsExt::custom_flags",
        MetadataFileType = "std::fs::Metadata::file_type",
        MetadataIsDir = "std::fs::Metadata::is_dir",
        MetadataIsFile = "std::fs::Metadata::is_file",
        MetadataIsSymlink = "std::fs::Metadata::is_symlink",
        MetadataLen = "std::fs::Metadata::len",
        MetadataPermissions = "std::fs::Metadata::permissions",
        MetadataModified = "std::fs::Metadata::modified",
        MetadataAccessed = "std::fs::Metadata::accessed",
        MetadataCreated = "std::fs::Metadata::created",
        MetadataDev = "std::os::unix::fs::MetadataExt::dev",
        MetadataIno = "std::os::unix::fs::MetadataExt::ino",
        MetadataMode = "std::os::unix::fs::MetadataExt::mode",
        MetadataNlink = "std::os::unix::fs::MetadataExt::nlink",
        MetadataUid = "std::os::unix::fs::MetadataExt::uid",
        MetadataGid = "std::os::unix::fs::MetadataExt::gid",
        MetadataRdev = "std::os::unix::fs::MetadataExt::rdev",
        MetadataSize = "std::os::unix::fs::MetadataExt::size",
        MetadataAtime = "std::os::unix::fs::MetadataExt::atime",
        MetadataAtimeNsec = "std::os::unix::fs::MetadataExt::atime_nsec",
        MetadataMtime = "std::os::unix::fs::MetadataExt::mtime",
        MetadataMtimeNsec = "std::os::unix::fs::MetadataExt::mtime_nsec",
        MetadataCtime = "std::os::unix::fs::MetadataExt::ctime",
        MetadataCtimeNsec = "std::os::unix::fs::MetadataExt::ctime_nsec",
        MetadataBlksize = "std::os::unix::fs::MetadataExt::blksize",
        MetadataBlocks = "std::os::unix::fs::MetadataExt::blocks",
        FileTypeIsDir = "std::fs::FileType::is_dir",
        FileTypeIsFile = "std::fs::FileType::is_file",
        FileTypeIsSymlink = "std::fs::FileType::is_symlink",
        FileTypeIsBlockDevice = "std::os::unix::fs::FileTypeExt::is_block_device",
        FileTypeIsCharDevice = "std::os::unix::fs::FileTypeExt::is_char_device",
        FileTypeIsFifo = "std::os::unix::fs::FileTypeExt::is_fifo",
        FileTypeIsSocket = "std::os::unix::fs::FileTypeExt::is_socket",
        PermissionsReadonly = "std::fs::Permissions::readonly",
        PermissionsSetReadonly = "std::fs::Permissions::set_readonly",
        PermissionsMode = "std::os::unix::fs::PermissionsExt::mode",
        PermissionsSetMode = "std::os::unix::fs::PermissionsExt::set_mode",
        PermissionsFromMode = "std::os::unix::fs::PermissionsExt::from_mode",
        DirEntryPath = "std::fs::DirEntry::path",
        DirEntryMetadata = "std::fs::DirEntry::metadata",
        DirEntryFileType = "std::fs::DirEntry::file_type",
        DirEntryFileName = "std::fs::DirEntry::file_name",
        DirEntryIno = "std::os::unix::fs::DirEntryExt::ino",
        DirBuilderNew = "std::fs::DirBuilder::new",
        DirBuilderRecursive = "std::fs::DirBuilder::recursive",
        DirBuilderCreate = "std::fs::DirBuilder::create",
        DirBuilderMode = "std::os::unix::fs::DirBuilderExt::mode",
        FileTimesNew = "std::fs::FileTimes::new",
        FileTimesSetAccessed = "std::fs::FileTimes::set_accessed",
        FileTimesSetModified = "std::fs::FileTimes::set_modified",
        PathExists = "std::path::Path::exists",
        PathTryExists = "std::path::Path::try_exists",
        PathIsFile = "std::path::Path::is_file",
        PathIsDir = "std::path::Path::is_dir",
        PathIsSymlink = "std::path::Path::is_symlink",
        PathMetadata = "std::path::Path::metadata",
        PathSymlinkMetadata = "std::path::Path::symlink_metadata",
        PathCanonicalize = "std::path::Path::canonicalize",
        PathReadLink = "std::path::Path::read_link",
        PathReadDir = "std::path::Path::read_dir",
        Absolute = "std::path::absolute",
    }
}

impl FsFunction {
    /// What each operand from the first is viewed as, in order, where the function views it by
    /// an `AsRef` it is bound by and takes it by value; `None` past the last it views.
    pub const fn viewed(self) -> &'static [Viewed] {
        match self {
            Self::Read
            | Self::ReadToString
            | Self::SetTimes
            | Self::SetTimesNofollow
            | Self::RemoveFile
            | Self::Metadata
            | Self::SymlinkMetadata
            | Self::ReadLink
            | Self::Canonicalize
            | Self::CreateDir
            | Self::CreateDirAll
            | Self::RemoveDir
            | Self::RemoveDirAll
            | Self::ReadDir
            | Self::SetPermissions
            | Self::SetPermissionsNofollow
            | Self::Exists
            | Self::Chown
            | Self::Lchown
            | Self::FileOpen
            | Self::FileOpenBuffered
            | Self::FileCreate
            | Self::FileCreateBuffered
            | Self::FileCreateNew
            | Self::Absolute => &[Viewed::Path],
            Self::Write => &[Viewed::Path, Viewed::Bytes],
            Self::Rename
            | Self::RenameNoreplace
            | Self::Copy
            | Self::HardLink
            | Self::SoftLink
            | Self::Symlink => &[Viewed::Path, Viewed::Path],
            // A method's receiver comes first; what it views follows it.
            Self::OpenOptionsOpen | Self::DirBuilderCreate => &[],
            Self::FileOptions
            | Self::FileSyncAll
            | Self::FileSyncData
            | Self::FileLock
            | Self::FileLockShared
            | Self::FileTryLock
            | Self::FileTryLockShared
            | Self::FileUnlock
            | Self::FileSetLen
            | Self::FileMetadata
            | Self::FileTryClone
            | Self::FileSetPermissions
            | Self::FileSetTimes
            | Self::FileSetModified
            | Self::OpenOptionsNew
            | Self::OpenOptionsRead
            | Self::OpenOptionsWrite
            | Self::OpenOptionsAppend
            | Self::OpenOptionsTruncate
            | Self::OpenOptionsCreate
            | Self::OpenOptionsCreateNew
            | Self::OpenOptionsMode
            | Self::OpenOptionsCustomFlags
            | Self::MetadataFileType
            | Self::MetadataIsDir
            | Self::MetadataIsFile
            | Self::MetadataIsSymlink
            | Self::MetadataLen
            | Self::MetadataPermissions
            | Self::MetadataModified
            | Self::MetadataAccessed
            | Self::MetadataCreated
            | Self::MetadataDev
            | Self::MetadataIno
            | Self::MetadataMode
            | Self::MetadataNlink
            | Self::MetadataUid
            | Self::MetadataGid
            | Self::MetadataRdev
            | Self::MetadataSize
            | Self::MetadataAtime
            | Self::MetadataAtimeNsec
            | Self::MetadataMtime
            | Self::MetadataMtimeNsec
            | Self::MetadataCtime
            | Self::MetadataCtimeNsec
            | Self::MetadataBlksize
            | Self::MetadataBlocks
            | Self::FileTypeIsDir
            | Self::FileTypeIsFile
            | Self::FileTypeIsSymlink
            | Self::FileTypeIsBlockDevice
            | Self::FileTypeIsCharDevice
            | Self::FileTypeIsFifo
            | Self::FileTypeIsSocket
            | Self::PermissionsReadonly
            | Self::PermissionsSetReadonly
            | Self::PermissionsMode
            | Self::PermissionsSetMode
            | Self::PermissionsFromMode
            | Self::DirEntryPath
            | Self::DirEntryMetadata
            | Self::DirEntryFileType
            | Self::DirEntryFileName
            | Self::DirEntryIno
            | Self::DirBuilderNew
            | Self::DirBuilderRecursive
            | Self::DirBuilderMode
            | Self::FileTimesNew
            | Self::FileTimesSetAccessed
            | Self::FileTimesSetModified
            | Self::PathExists
            | Self::PathTryExists
            | Self::PathIsFile
            | Self::PathIsDir
            | Self::PathIsSymlink
            | Self::PathMetadata
            | Self::PathSymlinkMetadata
            | Self::PathCanonicalize
            | Self::PathReadLink
            | Self::PathReadDir => &[],
        }
    }

    /// The name of the runtime's function that makes the call, the same in each back end's
    /// runtime.
    pub const fn runtime_name(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::ReadToString => "readToString",
            Self::Write => "write",
            Self::SetTimes => "setTimes",
            Self::SetTimesNofollow => "setTimesNofollow",
            Self::RemoveFile => "removeFile",
            Self::Metadata => "metadata",
            Self::SymlinkMetadata => "symlinkMetadata",
            Self::Rename => "rename",
            Self::RenameNoreplace => "renameNoreplace",
            Self::Copy => "copy",
            Self::HardLink => "hardLink",
            Self::SoftLink => "softLink",
            Self::Symlink => "symlink",
            Self::Chown => "chown",
            Self::Lchown => "lchown",
            Self::ReadLink => "readLink",
            Self::Canonicalize => "canonicalize",
            Self::CreateDir => "createDir",
            Self::CreateDirAll => "createDirAll",
            Self::RemoveDir => "removeDir",
            Self::RemoveDirAll => "removeDirAll",
            Self::ReadDir => "readDir",
            Self::SetPermissions => "setPermissions",
            Self::SetPermissionsNofollow => "setPermissionsNofollow",
            Self::Exists => "exists",
            Self::FileOpen => "fileOpen",
            Self::FileOpenBuffered => "fileOpenBuffered",
            Self::FileCreate => "fileCreate",
            Self::FileCreateBuffered => "fileCreateBuffered",
            Self::FileCreateNew => "fileCreateNew",
            Self::FileOptions => "fileOptions",
            Self::FileSyncAll => "fileSyncAll",
            Self::FileSyncData => "fileSyncData",
            Self::FileLock => "fileLock",
            Self::FileLockShared => "fileLockShared",
            Self::FileTryLock => "fileTryLock",
            Self::FileTryLockShared => "fileTryLockShared",
            Self::FileUnlock => "fileUnlock",
            Self::FileSetLen => "fileSetLen",
            Self::FileMetadata => "fileMetadata",
            Self::FileTryClone => "fileTryClone",
            Self::FileSetPermissions => "fileSetPermissions",
            Self::FileSetTimes => "fileSetTimes",
            Self::FileSetModified => "fileSetModified",
            Self::OpenOptionsNew => "openOptionsNew",
            Self::OpenOptionsRead => "openOptionsRead",
            Self::OpenOptionsWrite => "openOptionsWrite",
            Self::OpenOptionsAppend => "openOptionsAppend",
            Self::OpenOptionsTruncate => "openOptionsTruncate",
            Self::OpenOptionsCreate => "openOptionsCreate",
            Self::OpenOptionsCreateNew => "openOptionsCreateNew",
            Self::OpenOptionsOpen => "openOptionsOpen",
            Self::OpenOptionsMode => "openOptionsMode",
            Self::OpenOptionsCustomFlags => "openOptionsCustomFlags",
            Self::MetadataFileType => "metadataFileType",
            Self::MetadataIsDir => "metadataIsDir",
            Self::MetadataIsFile => "metadataIsFile",
            Self::MetadataIsSymlink => "metadataIsSymlink",
            Self::MetadataLen => "metadataLen",
            Self::MetadataPermissions => "metadataPermissions",
            Self::MetadataModified => "metadataModified",
            Self::MetadataAccessed => "metadataAccessed",
            Self::MetadataCreated => "metadataCreated",
            Self::MetadataDev => "metadataDev",
            Self::MetadataIno => "metadataIno",
            Self::MetadataMode => "metadataMode",
            Self::MetadataNlink => "metadataNlink",
            Self::MetadataUid => "metadataUid",
            Self::MetadataGid => "metadataGid",
            Self::MetadataRdev => "metadataRdev",
            Self::MetadataSize => "metadataSize",
            Self::MetadataAtime => "metadataAtime",
            Self::MetadataAtimeNsec => "metadataAtimeNsec",
            Self::MetadataMtime => "metadataMtime",
            Self::MetadataMtimeNsec => "metadataMtimeNsec",
            Self::MetadataCtime => "metadataCtime",
            Self::MetadataCtimeNsec => "metadataCtimeNsec",
            Self::MetadataBlksize => "metadataBlksize",
            Self::MetadataBlocks => "metadataBlocks",
            Self::FileTypeIsDir => "fileTypeIsDir",
            Self::FileTypeIsFile => "fileTypeIsFile",
            Self::FileTypeIsSymlink => "fileTypeIsSymlink",
            Self::FileTypeIsBlockDevice => "fileTypeIsBlockDevice",
            Self::FileTypeIsCharDevice => "fileTypeIsCharDevice",
            Self::FileTypeIsFifo => "fileTypeIsFifo",
            Self::FileTypeIsSocket => "fileTypeIsSocket",
            Self::PermissionsReadonly => "permissionsReadonly",
            Self::PermissionsSetReadonly => "permissionsSetReadonly",
            Self::PermissionsMode => "permissionsMode",
            Self::PermissionsSetMode => "permissionsSetMode",
            Self::PermissionsFromMode => "permissionsFromMode",
            Self::DirEntryPath => "dirEntryPath",
            Self::DirEntryMetadata => "dirEntryMetadata",
            Self::DirEntryFileType => "dirEntryFileType",
            Self::DirEntryFileName => "dirEntryFileName",
            Self::DirEntryIno => "dirEntryIno",
            Self::DirBuilderNew => "dirBuilderNew",
            Self::DirBuilderRecursive => "dirBuilderRecursive",
            Self::DirBuilderCreate => "dirBuilderCreate",
            Self::DirBuilderMode => "dirBuilderMode",
            Self::FileTimesNew => "fileTimesNew",
            Self::FileTimesSetAccessed => "fileTimesSetAccessed",
            Self::FileTimesSetModified => "fileTimesSetModified",
            Self::PathExists => "pathExists",
            Self::PathTryExists => "pathTryExists",
            Self::PathIsFile => "pathIsFile",
            Self::PathIsDir => "pathIsDir",
            Self::PathIsSymlink => "pathIsSymlink",
            Self::PathMetadata => "pathMetadata",
            Self::PathSymlinkMetadata => "pathSymlinkMetadata",
            Self::PathCanonicalize => "pathCanonicalize",
            Self::PathReadLink => "pathReadLink",
            Self::PathReadDir => "pathReadDir",
            Self::Absolute => "absolute",
        }
    }

    /// What the method of a receiver views of the operand after its receiver, by `AsRef<Path>`.
    pub const fn views_after_receiver(self) -> bool {
        matches!(self, Self::OpenOptionsOpen | Self::DirBuilderCreate)
    }
}

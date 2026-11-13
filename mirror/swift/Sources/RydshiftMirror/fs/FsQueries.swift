/// The methods of what `stat` gives, of a directory's entries, of `DirBuilder` and `FileTimes`,
/// and `Path`'s that ask the file system.
extension Fs {
    // MARK: `Metadata` and `MetadataExt`

    public static func metadataFileType(_ metadata: FsMetadata) -> FsFileType { metadata.fileType }
    public static func metadataIsDir(_ metadata: FsMetadata) -> Swift.Bool { metadata.fileType.masked == FsModes.directory }
    public static func metadataIsFile(_ metadata: FsMetadata) -> Swift.Bool { metadata.fileType.masked == FsModes.regular }
    public static func metadataIsSymlink(_ metadata: FsMetadata) -> Swift.Bool { metadata.fileType.masked == FsModes.symlink }
    public static func metadataLen(_ metadata: FsMetadata) -> Swift.UInt64 { metadata.len }
    public static func metadataPermissions(_ metadata: FsMetadata) -> FsPermissions { metadata.permissions }

    public static func metadataModified(_ metadata: FsMetadata) -> RustResult<SystemTime, IoError> {
        .ok(SystemTime(time: metadata.modified))
    }

    public static func metadataAccessed(_ metadata: FsMetadata) -> RustResult<SystemTime, IoError> {
        .ok(SystemTime(time: metadata.accessed))
    }

    public static func metadataCreated(_ metadata: FsMetadata) -> RustResult<SystemTime, IoError> { metadata.created }

    public static func metadataDev(_ metadata: FsMetadata) -> Swift.UInt64 { metadata.dev }
    public static func metadataIno(_ metadata: FsMetadata) -> Swift.UInt64 { metadata.ino }
    public static func metadataMode(_ metadata: FsMetadata) -> UInt32 { metadata.mode }
    public static func metadataNlink(_ metadata: FsMetadata) -> Swift.UInt64 { metadata.nlink }
    public static func metadataUid(_ metadata: FsMetadata) -> UInt32 { metadata.uid }
    public static func metadataGid(_ metadata: FsMetadata) -> UInt32 { metadata.gid }
    public static func metadataRdev(_ metadata: FsMetadata) -> Swift.UInt64 { metadata.rdev }
    public static func metadataSize(_ metadata: FsMetadata) -> Swift.UInt64 { metadata.len }
    public static func metadataAtime(_ metadata: FsMetadata) -> Int64 { metadata.accessed.seconds }
    public static func metadataAtimeNsec(_ metadata: FsMetadata) -> Int64 { Int64(metadata.accessed.nanos) }
    public static func metadataMtime(_ metadata: FsMetadata) -> Int64 { metadata.modified.seconds }
    public static func metadataMtimeNsec(_ metadata: FsMetadata) -> Int64 { Int64(metadata.modified.nanos) }
    public static func metadataCtime(_ metadata: FsMetadata) -> Int64 { metadata.changed.seconds }
    public static func metadataCtimeNsec(_ metadata: FsMetadata) -> Int64 { Int64(metadata.changed.nanos) }
    public static func metadataBlksize(_ metadata: FsMetadata) -> Swift.UInt64 { Swift.UInt64(bitPattern: metadata.blksize) }
    public static func metadataBlocks(_ metadata: FsMetadata) -> Swift.UInt64 { Swift.UInt64(bitPattern: metadata.blocks) }

    // MARK: `FileType` and `FileTypeExt`

    public static func fileTypeIsDir(_ type: FsFileType) -> Swift.Bool { type.masked == FsModes.directory }
    public static func fileTypeIsFile(_ type: FsFileType) -> Swift.Bool { type.masked == FsModes.regular }
    public static func fileTypeIsSymlink(_ type: FsFileType) -> Swift.Bool { type.masked == FsModes.symlink }
    public static func fileTypeIsBlockDevice(_ type: FsFileType) -> Swift.Bool { type.masked == FsModes.blockDevice }
    public static func fileTypeIsCharDevice(_ type: FsFileType) -> Swift.Bool { type.masked == FsModes.characterDevice }
    public static func fileTypeIsFifo(_ type: FsFileType) -> Swift.Bool { type.masked == FsModes.fifo }
    public static func fileTypeIsSocket(_ type: FsFileType) -> Swift.Bool { type.masked == FsModes.socket }

    // MARK: `Permissions` and `PermissionsExt`

    public static func permissionsReadonly(_ permissions: FsPermissions) -> Swift.Bool { permissions.mode & 0o222 == 0 }

    public static func permissionsSetReadonly(_ permissions: MutRef<FsPermissions>, _ readonly: Swift.Bool) {
        let mode = permissions.value.mode
        permissions.value = FsPermissions(mode: FsModes.narrowed(readonly ? mode & ~0o222 : mode | 0o222))
    }

    public static func permissionsMode(_ permissions: FsPermissions) -> UInt32 { permissions.mode }

    public static func permissionsSetMode(_ permissions: MutRef<FsPermissions>, _ mode: UInt32) {
        permissions.value = FsPermissions(mode: FsModes.narrowed(mode))
    }

    public static func permissionsFromMode(_ mode: UInt32) -> FsPermissions { FsPermissions(mode: FsModes.narrowed(mode)) }

    // MARK: `DirEntry` and `DirEntryExt`

    public static func dirEntryPath(_ entry: FsDirEntry) throws(Panic) -> Vec<UInt8> { try entry.path() }
    public static func dirEntryFileName(_ entry: FsDirEntry) -> Vec<UInt8> { OsStrs.made(entry.name) }
    public static func dirEntryMetadata(_ entry: FsDirEntry) -> RustResult<FsMetadata, IoError> { entry.metadata }
    public static func dirEntryFileType(_ entry: FsDirEntry) -> RustResult<FsFileType, IoError> { entry.fileType }
    public static func dirEntryIno(_ entry: FsDirEntry) -> Swift.UInt64 { entry.ino }

    // MARK: `DirBuilder` and `DirBuilderExt`

    public static func dirBuilderNew() -> FsDirBuilder { FsDirBuilder() }

    public static func dirBuilderRecursive(_ builder: MutRef<FsDirBuilder>, _ recursive: Swift.Bool) -> MutRef<FsDirBuilder> {
        builder.value = FsDirBuilder(recursive: recursive, mode: builder.value.mode)
        return builder
    }

    public static func dirBuilderMode(_ builder: MutRef<FsDirBuilder>, _ mode: UInt32) -> MutRef<FsDirBuilder> {
        builder.value = FsDirBuilder(recursive: builder.value.recursive, mode: mode)
        return builder
    }

    public static func dirBuilderCreate(_ builder: FsDirBuilder, _ path: Vec<UInt8>) -> RustResult<(), IoError> {
        builder.recursive ? FsDirectories.makeAll(path, builder.mode) : FsDirectories.make(path.elements, builder.mode)
    }

    // MARK: `FileTimes`

    public static func fileTimesNew() -> FsFileTimes { FsFileTimes() }

    public static func fileTimesSetAccessed(_ times: FsFileTimes, _ accessed: SystemTime) -> FsFileTimes {
        FsFileTimes(accessed: accessed, modified: times.modified)
    }

    public static func fileTimesSetModified(_ times: FsFileTimes, _ modified: SystemTime) -> FsFileTimes {
        FsFileTimes(accessed: times.accessed, modified: modified)
    }

    // MARK: `Path`

    public static func pathExists(_ path: Vec<UInt8>) -> Swift.Bool {
        if case .ok = metadata(path) { return true }
        return false
    }

    public static func pathTryExists(_ path: Vec<UInt8>) -> RustResult<Swift.Bool, IoError> { exists(path) }

    public static func pathIsFile(_ path: Vec<UInt8>) -> Swift.Bool {
        if case .ok(let found) = metadata(path) { return found.fileType.masked == FsModes.regular }
        return false
    }

    public static func pathIsDir(_ path: Vec<UInt8>) -> Swift.Bool {
        if case .ok(let found) = metadata(path) { return found.fileType.masked == FsModes.directory }
        return false
    }

    public static func pathIsSymlink(_ path: Vec<UInt8>) -> Swift.Bool {
        if case .ok(let found) = symlinkMetadata(path) { return found.fileType.masked == FsModes.symlink }
        return false
    }

    public static func pathMetadata(_ path: Vec<UInt8>) -> RustResult<FsMetadata, IoError> { metadata(path) }
    public static func pathSymlinkMetadata(_ path: Vec<UInt8>) -> RustResult<FsMetadata, IoError> { symlinkMetadata(path) }
    public static func pathCanonicalize(_ path: Vec<UInt8>) -> RustResult<Vec<UInt8>, IoError> { canonicalize(path) }
    public static func pathReadLink(_ path: Vec<UInt8>) -> RustResult<Vec<UInt8>, IoError> { readLink(path) }
    public static func pathReadDir(_ path: Vec<UInt8>) -> RustResult<FsReadDir, IoError> { readDir(path) }
}

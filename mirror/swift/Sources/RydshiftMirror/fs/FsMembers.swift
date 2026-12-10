#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

extension Fs {
    /// `open_from`: the source opened and checked to be a file.
    static func openedSource(_ from: Vec<UInt8>) -> RustResult<(FsFile, FsMetadata), IoError> {
        let reader: FsFile
        switch fileOpen(from) {
        case .ok(let opened): reader = opened
        case .err(let error): return .err(error)
        }
        switch reader.metadata {
        case .ok(let found) where found.fileType.masked == FsModes.regular: return .ok((reader, found))
        case .ok:
            reader.closed()
            return .err(IoError(kind: "InvalidInput", message: "the source path is neither a regular file nor a symlink to a regular file"))
        case .err(let error):
            reader.closed()
            return .err(error)
        }
    }

    /// `open_to_and_set_permissions`: the target made with the source's mode, truncated, and its
    /// permissions set where it is a file.
    static func openedTarget(_ to: Vec<UInt8>, _ source: FsMetadata) -> RustResult<(FsFile, FsMetadata), IoError> {
        let writer: FsFile
        let opened = FsFile.opened(to) { (options: inout FsOpenOptions) in
            options.mode = source.mode
            options.write = true
            options.create = true
            options.truncate = true
        }
        switch opened {
        case .ok(let file): writer = file
        case .err(let error): return .err(error)
        }
        let found: FsMetadata
        switch writer.metadata {
        case .ok(let metadata): found = metadata
        case .err(let error):
            writer.closed()
            return .err(error)
        }
        if found.fileType.masked == FsModes.regular, case .err(let error) = writer.setPermissions(source.permissions) {
            writer.closed()
            return .err(error)
        }
        return .ok((writer, found))
    }

    /// `fs::copy`: the source opened and checked to be a file, then copied with its permissions;
    /// how many bytes it holds. Darwin clones it where it can, then copies it with `fcopyfile`;
    /// elsewhere each byte is read and written, as `io::copy` copies a file.
    public static func copy(_ from: Vec<UInt8>, _ to: Vec<UInt8>) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        let (reader, source): (FsFile, FsMetadata)
        switch openedSource(from) {
        case .ok(let opened): (reader, source) = opened
        case .err(let error): return .err(error)
        }
        defer { reader.closed() }
        switch clonedFile(reader, to) {
        case .ok?: return .ok(source.len)
        case .err(let error)?: return .err(error)
        case nil: break
        }
        let (writer, target): (FsFile, FsMetadata)
        switch openedTarget(to, source) {
        case .ok(let opened): (writer, target) = opened
        case .err(let error): return .err(error)
        }
        defer { writer.closed() }
        if let copied = copiedByFile(reader, writer, target) { return copied }
        return try copiedThrough(reader, writer)
    }

    #if canImport(Darwin)
        /// `fclonefileat` of the source to `to`: nil where the volume, a target that exists or
        /// another device keeps it from cloning, which `fcopyfile` copies then.
        static func clonedFile(_ reader: FsFile, _ to: Vec<UInt8>) -> RustResult<(), IoError>? {
            let cloned = withPath(to) { (target: UnsafePointer<CChar>) in
                FsCalls.unit(FsCalls.checked(fclonefileat(reader.fd, AT_FDCWD, target, 0)))
            }
            if case .err(let error) = cloned, [ENOTSUP, EEXIST, EXDEV].contains(IoError.rawOsError(error) ?? 0) {
                return nil
            }
            return cloned
        }

        /// `fcopyfile` of the data, and of the metadata where the target is a file: how many bytes.
        static func copiedByFile(_ reader: FsFile, _ writer: FsFile, _ target: FsMetadata) -> RustResult<Swift.UInt64, IoError>? {
            guard let state = copyfile_state_alloc() else { return .err(IoError(code: errno)) }
            defer { _ = copyfile_state_free(state) }
            let flags =
                target.fileType.masked == FsModes.regular
                ? copyfile_flags_t(COPYFILE_METADATA | COPYFILE_DATA) : copyfile_flags_t(COPYFILE_DATA)
            if case .err(let error) = FsCalls.checked(fcopyfile(reader.fd, writer.fd, state, flags)) { return .err(error) }
            var copied: off_t = 0
            if case .err(let error) = FsCalls.checked(copyfile_state_get(state, UInt32(COPYFILE_STATE_COPIED), &copied)) {
                return .err(error)
            }
            return .ok(Swift.UInt64(bitPattern: Int64(copied)))
        }
    #else
        /// No system's clone: nil, and the copy reads and writes.
        static func clonedFile(_ reader: FsFile, _ to: Vec<UInt8>) -> RustResult<(), IoError>? { nil }

        static func copiedByFile(_ reader: FsFile, _ writer: FsFile, _ target: FsMetadata) -> RustResult<Swift.UInt64, IoError>? {
            nil
        }
    #endif

    /// Every byte left of `reader` written to `writer`, an interrupted read tried again: how many.
    static func copiedThrough(_ reader: FsFile, _ writer: FsFile) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        var total: Swift.UInt64 = 0
        let buffer = Vec<UInt8>(
            elements: [UInt8](repeating: 0, count: IoReads.defaultBufSize), growth: .bytes,
            cap: Swift.UInt(IoReads.defaultBufSize))
        var held = writer
        let place = MutRef(get: { held }, set: { value in held = value })
        while true {
            let read: Swift.UInt
            switch reader.read(MutSlice(vector: buffer)) {
            case .ok(let count): read = count
            case .err(let error) where IoError.kind(error) == "Interrupted": continue
            case .err(let error): return .err(error)
            }
            if read == 0 { return .ok(total) }
            let written = try FsFile.IoWrite.writeAll(place, buffer.elements[..<Swift.Int(read)])
            if case .err(let error) = written { return .err(error) }
            total += Swift.UInt64(read)
        }
    }

    /// `path::absolute`: the path's components after any leading `.`, on the working directory
    /// where it is relative, on `//` where it begins with exactly two; a trailing separator kept.
    public static func absolute(_ path: Vec<UInt8>) throws(Panic) -> RustResult<Vec<UInt8>, IoError> {
        if path.elements.isEmpty { return .err(IoError(kind: "InvalidInput", message: "cannot make an empty path absolute")) }
        let stripped: Vec<UInt8>
        switch Paths.stripPrefix(path, OsStrs.made([0x2E])) {
        case .ok(let rest): stripped = rest
        case .err: stripped = path
        }
        let parts = Paths.components(stripped)
        let bytes = path.elements
        let normalized: Vec<UInt8>
        if Paths.isAbsolute(path) {
            let doubled = bytes.starts(with: [0x2F, 0x2F]) && !bytes.starts(with: [0x2F, 0x2F, 0x2F])
            if doubled { _ = try parts.next() }
            normalized = doubled ? OsStrs.made([0x2F, 0x2F]) : OsStrs.new()
        } else {
            switch Env.currentDir() {
            case .ok(let directory): normalized = directory
            case .err(let error): return .err(error)
            }
        }
        while let part = try parts.next() { try Paths.push(normalized, part.asOsStr()) }
        if bytes.last == 0x2F { try Paths.push(normalized, OsStrs.new()) }
        return .ok(normalized)
    }

    // MARK: `File`

    public static func fileOpen(_ path: Vec<UInt8>) -> RustResult<FsFile, IoError> {
        FsFile.opened(path) { (options: inout FsOpenOptions) in options.read = true }
    }

    public static func fileCreate(_ path: Vec<UInt8>) -> RustResult<FsFile, IoError> {
        FsFile.opened(path) { (options: inout FsOpenOptions) in
            options.write = true
            options.create = true
            options.truncate = true
        }
    }

    public static func fileCreateNew(_ path: Vec<UInt8>) -> RustResult<FsFile, IoError> {
        FsFile.opened(path) { (options: inout FsOpenOptions) in
            options.read = true
            options.write = true
            options.createNew = true
        }
    }

    public static func fileOpenBuffered(_ path: Vec<UInt8>) -> RustResult<BufReader<FsFile>, IoError> {
        switch fileOpen(path) {
        case .ok(let file): return .ok(BufReader.new(file))
        case .err(let error): return .err(error)
        }
    }

    public static func fileCreateBuffered(_ path: Vec<UInt8>) throws(Panic) -> RustResult<BufWriter<FsFile>, IoError> {
        switch fileCreate(path) {
        case .ok(let file): return .ok(try BufWriter.new(file, FsFile.IoWrite.self))
        case .err(let error): return .err(error)
        }
    }

    public static func fileOptions() -> FsOpenOptions { FsOpenOptions() }
    public static func fileSyncAll(_ file: FsFile) -> RustResult<(), IoError> { file.syncAll() }
    public static func fileSyncData(_ file: FsFile) -> RustResult<(), IoError> { file.syncData() }
    public static func fileLock(_ file: FsFile) -> RustResult<(), IoError> { file.flocked(LOCK_EX) }
    public static func fileLockShared(_ file: FsFile) -> RustResult<(), IoError> { file.flocked(LOCK_SH) }
    public static func fileTryLock(_ file: FsFile) -> RustResult<(), FsTryLockError> { file.tried(LOCK_EX) }
    public static func fileTryLockShared(_ file: FsFile) -> RustResult<(), FsTryLockError> { file.tried(LOCK_SH) }
    public static func fileUnlock(_ file: FsFile) -> RustResult<(), IoError> { file.flocked(LOCK_UN) }
    public static func fileSetLen(_ file: FsFile, _ size: Swift.UInt64) -> RustResult<(), IoError> { file.setLen(size) }
    public static func fileMetadata(_ file: FsFile) -> RustResult<FsMetadata, IoError> { file.metadata }
    public static func fileTryClone(_ file: FsFile) -> RustResult<FsFile, IoError> { file.tryClone() }

    public static func fileSetPermissions(_ file: FsFile, _ permissions: FsPermissions) -> RustResult<(), IoError> {
        file.setPermissions(permissions)
    }

    public static func fileSetTimes(_ file: FsFile, _ times: FsFileTimes) -> RustResult<(), IoError> { file.setTimes(times) }

    public static func fileSetModified(_ file: FsFile, _ modified: SystemTime) -> RustResult<(), IoError> {
        file.setTimes(FsFileTimes(accessed: nil, modified: modified))
    }

    // MARK: `OpenOptions`

    public static func openOptionsNew() -> FsOpenOptions { FsOpenOptions() }

    /// A setter of `OpenOptions`, which gives the options back, as `&mut Self`.
    static func set(
        _ options: MutRef<FsOpenOptions>, _ change: (inout FsOpenOptions) -> Void
    ) -> MutRef<FsOpenOptions> {
        var changed = options.value
        change(&changed)
        options.value = changed
        return options
    }

    public static func openOptionsRead(_ options: MutRef<FsOpenOptions>, _ value: Swift.Bool) -> MutRef<FsOpenOptions> {
        set(options) { (held: inout FsOpenOptions) in held.read = value }
    }

    public static func openOptionsWrite(_ options: MutRef<FsOpenOptions>, _ value: Swift.Bool) -> MutRef<FsOpenOptions> {
        set(options) { (held: inout FsOpenOptions) in held.write = value }
    }

    public static func openOptionsAppend(_ options: MutRef<FsOpenOptions>, _ value: Swift.Bool) -> MutRef<FsOpenOptions> {
        set(options) { (held: inout FsOpenOptions) in held.append = value }
    }

    public static func openOptionsTruncate(_ options: MutRef<FsOpenOptions>, _ value: Swift.Bool) -> MutRef<FsOpenOptions> {
        set(options) { (held: inout FsOpenOptions) in held.truncate = value }
    }

    public static func openOptionsCreate(_ options: MutRef<FsOpenOptions>, _ value: Swift.Bool) -> MutRef<FsOpenOptions> {
        set(options) { (held: inout FsOpenOptions) in held.create = value }
    }

    public static func openOptionsCreateNew(_ options: MutRef<FsOpenOptions>, _ value: Swift.Bool) -> MutRef<FsOpenOptions> {
        set(options) { (held: inout FsOpenOptions) in held.createNew = value }
    }

    public static func openOptionsMode(_ options: MutRef<FsOpenOptions>, _ mode: UInt32) -> MutRef<FsOpenOptions> {
        set(options) { (held: inout FsOpenOptions) in held.mode = mode }
    }

    public static func openOptionsCustomFlags(_ options: MutRef<FsOpenOptions>, _ flags: Int32) -> MutRef<FsOpenOptions> {
        set(options) { (held: inout FsOpenOptions) in held.customFlags = flags }
    }

    public static func openOptionsOpen(_ options: FsOpenOptions, _ path: Vec<UInt8>) -> RustResult<FsFile, IoError> {
        options.open(path.elements)
    }
}

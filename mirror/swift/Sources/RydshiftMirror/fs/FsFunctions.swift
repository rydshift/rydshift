#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
    import RydshiftSystem
#endif

/// `std::fs`, `Path`'s functions that ask the file system and `path::absolute`, each as Rust's
/// Unix library runs it, by the names the IR gives them.
public enum Fs {
    /// `call` of the C string of `path`, refused as `run_path_with_cstr` refuses one that holds
    /// a NUL byte.
    static func withPath<Given>(_ path: Vec<UInt8>, _ call: (UnsafePointer<CChar>) -> RustResult<Given, IoError>)
        -> RustResult<Given, IoError>
    {
        if path.elements.contains(0) { return .err(Env.interiorNul()) }
        return Env.withCString(path.elements, call)
    }

    /// A call of two paths, each refused first as `run_path_with_cstr` refuses one.
    static func withPaths(
        _ first: Vec<UInt8>, _ second: Vec<UInt8>, _ call: (UnsafePointer<CChar>, UnsafePointer<CChar>) -> Int32
    ) -> RustResult<(), IoError> {
        withPath(first) { (source: UnsafePointer<CChar>) -> RustResult<(), IoError> in
            withPath(second) { (target: UnsafePointer<CChar>) -> RustResult<(), IoError> in
                FsCalls.unit(FsCalls.checked(call(source, target)))
            }
        }
    }

    static func unlinkPath(_ path: [UInt8]) -> RustResult<(), IoError> {
        removeFile(OsStrs.made(path))
    }

    /// `File::open` of `path`, `body` of it, and the file closed however `body` ends.
    static func withOpened<Given>(
        _ path: Vec<UInt8>, _ body: (FsFile) throws(Panic) -> RustResult<Given, IoError>
    ) throws(Panic) -> RustResult<Given, IoError> {
        let file: FsFile
        switch FsFile.opened(path, { (options: inout FsOpenOptions) in options.read = true }) {
        case .ok(let opened): file = opened
        case .err(let error): return .err(error)
        }
        defer { file.closed() }
        return try body(file)
    }

    /// The file's length, as `read` sizes its buffer by: none where its metadata cannot be read.
    static func sizeOf(_ file: FsFile) -> Swift.Int? {
        guard case .ok(let found) = file.metadata else { return nil }
        return Swift.Int(exactly: found.len) ?? Swift.Int.max
    }

    /// `fs::read`: a vector of exactly the file's length, then read to its end.
    public static func read(_ path: Vec<UInt8>) throws(Panic) -> RustResult<Vec<UInt8>, IoError> {
        try withOpened(path) { (file: FsFile) throws(Panic) -> RustResult<Vec<UInt8>, IoError> in
            let size = sizeOf(file)
            let bytes = OsStrs.new()
            if case .err = bytes.tryReserveExact(Swift.UInt(size ?? 0)) { return .err(IoError.fromKind("OutOfMemory")) }
            var held = file
            let place = MutRef(get: { held }, set: { value in held = value })
            switch try IoReads.defaultReadToEnd(FsFile.IoRead.self, place, bytes, sizeHint: size) {
            case .ok: return .ok(bytes)
            case .err(let error): return .err(error)
            }
        }
    }

    /// `fs::read_to_string`: a string of exactly the file's length, then read to its end.
    public static func readToString(_ path: Vec<UInt8>) throws(Panic) -> RustResult<RustString, IoError> {
        try withOpened(path) { (file: FsFile) throws(Panic) -> RustResult<RustString, IoError> in
            let size = sizeOf(file)
            let text = RustString()
            if case .err = text.tryReserveExact(Swift.UInt(size ?? 0)) { return .err(IoError.fromKind("OutOfMemory")) }
            var held = file
            let place = MutRef(get: { held }, set: { value in held = value })
            let filled = try IoReads.appendToString(text) { (bytes: Vec<UInt8>) throws(Panic) in
                try IoReads.defaultReadToEnd(FsFile.IoRead.self, place, bytes, sizeHint: size)
            }
            switch filled {
            case .ok: return .ok(text)
            case .err(let error): return .err(error)
            }
        }
    }

    /// `fs::write`: the file created, then the contents written whole.
    public static func write(_ path: Vec<UInt8>, _ contents: ArraySlice<UInt8>) throws(Panic) -> RustResult<(), IoError> {
        let file: FsFile
        switch fileCreate(path) {
        case .ok(let created): file = created
        case .err(let error): return .err(error)
        }
        defer { file.closed() }
        var held = file
        return try FsFile.IoWrite.writeAll(MutRef(get: { held }, set: { value in held = value }), contents)
    }

    public static func metadata(_ path: Vec<UInt8>) -> RustResult<FsMetadata, IoError> {
        if path.elements.contains(0) { return .err(Env.interiorNul()) }
        return FsMetadata.of(.path(path.elements, follow: true))
    }

    public static func symlinkMetadata(_ path: Vec<UInt8>) -> RustResult<FsMetadata, IoError> {
        if path.elements.contains(0) { return .err(Env.interiorNul()) }
        return FsMetadata.of(.path(path.elements, follow: false))
    }

    public static func removeFile(_ path: Vec<UInt8>) -> RustResult<(), IoError> {
        withPath(path) { (name: UnsafePointer<CChar>) in FsCalls.unit(FsCalls.checked(unlink(name))) }
    }

    public static func rename(_ from: Vec<UInt8>, _ to: Vec<UInt8>) -> RustResult<(), IoError> {
        withPaths(from, to) { (source: UnsafePointer<CChar>, target: UnsafePointer<CChar>) in renamed(source, target) }
    }

    public static func hardLink(_ original: Vec<UInt8>, _ link: Vec<UInt8>) -> RustResult<(), IoError> {
        withPaths(original, link) { (source: UnsafePointer<CChar>, target: UnsafePointer<CChar>) in
            linkat(AT_FDCWD, source, AT_FDCWD, target, 0)
        }
    }

    public static func softLink(_ original: Vec<UInt8>, _ link: Vec<UInt8>) -> RustResult<(), IoError> {
        withPaths(original, link) { (source: UnsafePointer<CChar>, target: UnsafePointer<CChar>) in linkedSymbolically(source, target) }
    }

    public static func symlink(_ original: Vec<UInt8>, _ link: Vec<UInt8>) -> RustResult<(), IoError> {
        softLink(original, link)
    }

    /// `rename_noreplace`: the system's rename that refuses a target that exists, and where the
    /// system has none, a hard link, which refuses one as well, then the old name unlinked.
    public static func renameNoreplace(_ from: Vec<UInt8>, _ to: Vec<UInt8>) -> RustResult<(), IoError> {
        #if canImport(Darwin)
            let renamed = withPaths(from, to) { (source: UnsafePointer<CChar>, target: UnsafePointer<CChar>) in
                renamex_np(source, target, UInt32(RENAME_EXCL))
            }
            let fallback = ENOTSUP
        #else
            let renamed = withPaths(from, to) { (source: UnsafePointer<CChar>, target: UnsafePointer<CChar>) in
                rydshift_rename_noreplace(source, target)
            }
            let fallback = ENOSYS
        #endif
        guard case .err(let error) = renamed, IoError.rawOsError(error) == fallback else { return renamed }
        if case .err(let linked) = hardLink(from, to) { return .err(linked) }
        return removeFile(from)
    }

    /// `read_link`: the link's target, in a vector of exactly its room.
    public static func readLink(_ path: Vec<UInt8>) -> RustResult<Vec<UInt8>, IoError> {
        withPath(path) { (name: UnsafePointer<CChar>) -> RustResult<Vec<UInt8>, IoError> in
            var capacity = 256
            while true {
                var buffer = [CChar](repeating: 0, count: capacity)
                let read = readlink(name, &buffer, capacity)
                if read == -1 { return .err(IoError(code: errno)) }
                if read != capacity {
                    return .ok(OsStrs.made(buffer.prefix(read).map { (character: CChar) in UInt8(bitPattern: character) }))
                }
                capacity *= 2
            }
        }
    }

    /// `canonicalize`: `realpath`'s answer, in a vector of exactly its room.
    public static func canonicalize(_ path: Vec<UInt8>) -> RustResult<Vec<UInt8>, IoError> {
        withPath(path) { (name: UnsafePointer<CChar>) -> RustResult<Vec<UInt8>, IoError> in
            guard let resolved = realpath(name, nil) else { return .err(IoError(code: errno)) }
            defer { free(resolved) }
            return .ok(OsStrs.made(Env.bytes(resolved)))
        }
    }

    public static func createDir(_ path: Vec<UInt8>) -> RustResult<(), IoError> {
        FsDirectories.make(path.elements, 0o777)
    }

    public static func createDirAll(_ path: Vec<UInt8>) -> RustResult<(), IoError> {
        FsDirectories.makeAll(path, 0o777)
    }

    public static func removeDir(_ path: Vec<UInt8>) -> RustResult<(), IoError> {
        withPath(path) { (name: UnsafePointer<CChar>) in FsCalls.unit(FsCalls.checked(rmdir(name))) }
    }

    public static func removeDirAll(_ path: Vec<UInt8>) -> RustResult<(), IoError> {
        FsDirectories.removeAll(path.elements)
    }

    /// `read_dir`: the stream of `path`, which its entries' paths are joined to.
    public static func readDir(_ path: Vec<UInt8>) -> RustResult<FsReadDir, IoError> {
        switch FsReadDir.opened(path.elements) {
        case .ok(let stream): return .ok(FsReadDir(stream, OsStrs.toOsString(path)))
        case .err(let error): return .err(error)
        }
    }

    public static func setPermissions(_ path: Vec<UInt8>, _ permissions: FsPermissions) -> RustResult<(), IoError> {
        withPath(path) { (name: UnsafePointer<CChar>) in
            FsCalls.unit(FsCalls.retried { chmod(name, mode_t(truncatingIfNeeded: permissions.mode)) })
        }
    }

    /// `os::unix::fs::chown`, of what a link names: an owner or a group left out stays as it is.
    public static func chown(_ path: Vec<UInt8>, _ uid: UInt32?, _ gid: UInt32?) -> RustResult<(), IoError> {
        withPath(path) { (name: UnsafePointer<CChar>) in
            FsCalls.unit(FsCalls.checked(fchownat(AT_FDCWD, name, uid ?? .max, gid ?? .max, 0)))
        }
    }

    /// `os::unix::fs::lchown`, of a link itself.
    public static func lchown(_ path: Vec<UInt8>, _ uid: UInt32?, _ gid: UInt32?) -> RustResult<(), IoError> {
        withPath(path) { (name: UnsafePointer<CChar>) in
            FsCalls.unit(FsCalls.checked(fchownat(AT_FDCWD, name, uid ?? .max, gid ?? .max, AT_SYMLINK_NOFOLLOW)))
        }
    }

    /// `set_permissions_nofollow`: `fchmodat` not following a link; where the system refuses it as
    /// unsupported, the path opened without following a link and its descriptor changed, a link
    /// refused with the first error.
    public static func setPermissionsNofollow(_ path: Vec<UInt8>, _ permissions: FsPermissions) -> RustResult<(), IoError> {
        let changed = withPath(path) { (name: UnsafePointer<CChar>) in
            FsCalls.unit(FsCalls.retried {
                fchmodat(AT_FDCWD, name, mode_t(truncatingIfNeeded: permissions.mode), AT_SYMLINK_NOFOLLOW)
            })
        }
        guard case .err(let error) = changed, IoError.kind(error) == "Unsupported" else { return changed }
        let opened = FsFile.opened(path) { (options: inout FsOpenOptions) in
            options.read = true
            options.customFlags = O_NOFOLLOW
        }
        switch opened {
        case .ok(let file):
            defer { file.closed() }
            if case .err(let failed) = file.setPermissions(permissions) { return .err(failed) }
            return .ok(())
        case .err(let failed) where IoError.kind(failed) == "FilesystemLoop": return .err(error)
        case .err(let failed): return .err(failed)
        }
    }

    /// `fs::exists` and `Path::try_exists`: whether `stat` finds it, a failure but `NotFound`
    /// given.
    public static func exists(_ path: Vec<UInt8>) -> RustResult<Swift.Bool, IoError> {
        switch metadata(path) {
        case .ok: return .ok(true)
        case .err(let error) where IoError.kind(error) == "NotFound": return .ok(false)
        case .err(let error): return .err(error)
        }
    }

    /// `set_times` and `set_times_nofollow`: each time set of the file at `path`, followed past a
    /// link or not, and one left out kept as the file has it.
    static func setPathTimes(_ path: Vec<UInt8>, _ times: FsFileTimes, follow: Swift.Bool) -> RustResult<(), IoError> {
        let converted: [timespec]
        switch times.timespecs() {
        case .ok(let both): converted = both
        case .err(let error): return .err(error)
        }
        return withPath(path) { (name: UnsafePointer<CChar>) in
            FsCalls.unit(FsCalls.checked(utimensat(AT_FDCWD, name, converted, follow ? 0 : AT_SYMLINK_NOFOLLOW)))
        }
    }

    public static func setTimes(_ path: Vec<UInt8>, _ times: FsFileTimes) -> RustResult<(), IoError> {
        setPathTimes(path, times, follow: true)
    }

    public static func setTimesNofollow(_ path: Vec<UInt8>, _ times: FsFileTimes) -> RustResult<(), IoError> {
        setPathTimes(path, times, follow: false)
    }
}

/// The C library's `rename` and `symlink`, which `Fs`'s own of those names hide inside it.
private func renamed(_ source: UnsafePointer<CChar>, _ target: UnsafePointer<CChar>) -> Int32 {
    rename(source, target)
}

private func linkedSymbolically(_ source: UnsafePointer<CChar>, _ target: UnsafePointer<CChar>) -> Int32 {
    symlink(source, target)
}

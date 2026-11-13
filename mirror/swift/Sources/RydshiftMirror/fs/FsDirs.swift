#if canImport(Darwin)
    import Darwin
    typealias DirPointer = UnsafeMutablePointer<DIR>
#elseif canImport(Glibc)
    import Glibc
    typealias DirPointer = OpaquePointer
#endif

/// A directory's open stream, which `ReadDir` and each entry it gave hold, as Rust's `Arc` holds
/// it: closed once none does, what `closedir` reports ignored.
final class FsDirStream {
    let stream: DirPointer
    var holders = 1

    init(_ stream: DirPointer) {
        self.stream = stream
    }

    func held() -> FsDirStream {
        holders += 1
        return self
    }

    func release() {
        holders -= 1
        if holders == 0 { _ = closedir(stream) }
    }

    /// The descriptor the stream reads.
    var descriptor: Int32 { dirfd(stream) }

    /// `readdir`, `.` and `..` passed over: the next entry's name, inode and type, nil at the
    /// end, or the error the stream failed with.
    func next() -> RustResult<(name: [UInt8], ino: UInt64, type: UInt8), IoError>? {
        while true {
            errno = 0
            guard let entry = readdir(stream) else {
                return errno == 0 ? nil : .err(IoError(code: errno))
            }
            // An entry may be shorter than `dirent` declares it: its name is read where it begins,
            // up to its NUL, and no further.
            guard let offset = MemoryLayout<dirent>.offset(of: \dirent.d_name) else {
                fatalError("rydshift: a `dirent` without its name")
            }
            let name = Env.bytes(UnsafeRawPointer(entry).advanced(by: offset).assumingMemoryBound(to: CChar.self))
            if name == [0x2E] || name == [0x2E, 0x2E] { continue }
            return .ok((name, UInt64(entry.pointee.d_ino), UInt8(entry.pointee.d_type)))
        }
    }
}

/// `fs::ReadDir`: a directory's entries in the order `readdir` gives them, until it ends or fails.
public final class FsReadDir: Iter<RustResult<FsDirEntry, IoError>> {
    let stream: FsDirStream
    let root: Vec<UInt8>
    var ended = false

    init(_ stream: FsDirStream, _ root: Vec<UInt8>) {
        self.stream = stream
        self.root = root
    }

    override func nextImpl() throws(Panic) -> RustResult<FsDirEntry, IoError>? {
        if ended { return nil }
        guard let next = stream.next() else {
            ended = true
            return nil
        }
        switch next {
        case .ok(let entry):
            return .ok(FsDirEntry(stream: stream.held(), root: root, name: entry.name, ino: entry.ino, type: entry.type))
        case .err(let error):
            ended = true
            return .err(error)
        }
    }

    override func dropImpl() throws(Panic) { stream.release() }

    /// `opendir` of `path`.
    static func opened(_ path: [UInt8]) -> RustResult<FsDirStream, IoError> {
        if path.contains(0) { return .err(Env.interiorNul()) }
        let stream = Env.withCString(path) { (name: UnsafePointer<CChar>) in opendir(name) }
        guard let stream else { return .err(IoError(code: errno)) }
        return .ok(FsDirStream(stream))
    }
}

/// `fs::DirEntry`: its name in the directory its stream reads, the inode and type the stream
/// named, and the stream, which it keeps open.
public struct FsDirEntry {
    let stream: FsDirStream
    let root: Vec<UInt8>
    let name: [UInt8]
    let ino: UInt64
    let type: UInt8

    public func drop() throws(Panic) { stream.release() }

    func path() throws(Panic) -> Vec<UInt8> { try Paths.join(root, OsStrs.made(name)) }

    /// `fstatat` of its name in its stream's directory, a link not followed.
    var metadata: RustResult<FsMetadata, IoError> {
        let directory = stream.descriptor
        if directory == -1 { return .err(IoError(code: errno)) }
        return FsMetadata.of(.entry(directory, name))
    }

    /// The type its stream named, and `fstatat`'s where it named none.
    var fileType: RustResult<FsFileType, IoError> {
        let named: [Int32: UInt32] = [
            Int32(DT_CHR): FsModes.characterDevice, Int32(DT_FIFO): FsModes.fifo, Int32(DT_LNK): FsModes.symlink,
            Int32(DT_REG): FsModes.regular, Int32(DT_SOCK): FsModes.socket, Int32(DT_DIR): FsModes.directory,
            Int32(DT_BLK): FsModes.blockDevice,
        ]
        if let mode = named[Int32(type)] { return .ok(FsFileType(mode: mode)) }
        switch metadata {
        case .ok(let found): return .ok(found.fileType)
        case .err(let error): return .err(error)
        }
    }
}

/// `fs::DirBuilder`: whether it makes each missing ancestor, and the mode it makes them with.
public struct FsDirBuilder {
    var recursive = false
    var mode: UInt32 = 0o777
}

/// Making and removing directories, as Rust's Unix library does.
enum FsDirectories {
    /// `mkdir` of `path` with `mode`.
    static func make(_ path: [UInt8], _ mode: UInt32) -> RustResult<(), IoError> {
        if path.contains(0) { return .err(Env.interiorNul()) }
        return FsCalls.unit(FsCalls.checked(Env.withCString(path) { (name: UnsafePointer<CChar>) in
            mkdir(name, mode_t(truncatingIfNeeded: mode))
        }))
    }

    /// Whether `path` names a directory, as `Path::is_dir` asks.
    static func namesDir(_ path: [UInt8]) -> Swift.Bool {
        guard case .ok(let found) = FsMetadata.of(.path(path, follow: true)) else { return false }
        return found.fileType.masked == FsModes.directory
    }

    /// `DirBuilder::create_dir_all`: each ancestor tried from the path up until one is made or is
    /// a directory, then each left uncreated made from the top down.
    static func makeAll(_ path: Vec<UInt8>, _ mode: UInt32) -> RustResult<(), IoError> {
        if Paths.isEmpty(path) || Paths.parent(path) == nil { return .ok(()) }
        var uncreated: [[UInt8]] = []
        var ancestor: Vec<UInt8>? = path
        while let current = ancestor, !Paths.isEmpty(current), Paths.parent(current) != nil {
            switch make(current.elements, mode) {
            case .ok: ancestor = nil
            case .err(let error) where IoError.kind(error) == "NotFound":
                uncreated.append(current.elements)
                ancestor = Paths.parent(current)
            case .err(let error) where IoError.kind(error) == "AlreadyExists" && namesDir(current.elements):
                ancestor = nil
            case .err(let error): return .err(error)
            }
        }
        for directory in uncreated.reversed() {
            if case .err(let error) = make(directory, mode),
                IoError.kind(error) != "AlreadyExists" || !namesDir(directory)
            {
                return .err(error)
            }
        }
        return .ok(())
    }

    /// `openat` of `name` in `parent`, or from the working directory, as a directory that is no
    /// link.
    static func openedDirectory(_ parent: Int32?, _ name: [UInt8]) -> RustResult<Int32, IoError> {
        Env.withCString(name) { (path: UnsafePointer<CChar>) -> RustResult<Int32, IoError> in
            FsCalls.retried { openat(parent ?? AT_FDCWD, path, O_CLOEXEC | O_RDONLY | O_NOFOLLOW | O_DIRECTORY) }
        }
    }

    static func unlinked(_ parent: Int32, _ name: [UInt8], _ flags: Int32) -> RustResult<(), IoError> {
        Env.withCString(name) { (path: UnsafePointer<CChar>) -> RustResult<(), IoError> in
            FsCalls.unit(FsCalls.checked(unlinkat(parent, path, flags)))
        }
    }

    static func missing(_ error: IoError) -> Swift.Bool { IoError.rawOsError(error) == ENOENT }

    /// `remove_dir_all_recursive`: `name` opened as a directory that is no link, or unlinked from
    /// `parent` where it is none; what it holds removed through its descriptor, a child already
    /// gone passed over; then it.
    static func removeTree(_ parent: Int32?, _ name: [UInt8]) -> RustResult<(), IoError> {
        let fd: Int32
        switch openedDirectory(parent, name) {
        case .ok(let opened): fd = opened
        case .err(let error) where [ENOTDIR, ELOOP].contains(IoError.rawOsError(error) ?? 0):
            guard let parent else { return .err(error) }
            return unlinked(parent, name, 0)
        case .err(let error): return .err(error)
        }
        guard let stream = fdopendir(fd) else {
            let error = IoError(code: errno)
            _ = close(fd)
            return .err(error)
        }
        let directory = FsDirStream(stream)
        let emptied = removeChildren(directory)
        directory.release()
        if case .err = emptied { return emptied }
        let removed = unlinked(parent ?? AT_FDCWD, name, AT_REMOVEDIR)
        if case .err(let error) = removed, !missing(error) { return removed }
        return .ok(())
    }

    /// Each entry of `directory` removed through its descriptor: a directory, or one its stream
    /// named no type of, with all it holds, anything else unlinked; one already gone passed over.
    static func removeChildren(_ directory: FsDirStream) -> RustResult<(), IoError> {
        let fd = directory.descriptor
        while let next = directory.next() {
            let child: [UInt8]
            let type: UInt8
            switch next {
            case .ok(let entry): (child, type) = (entry.name, entry.type)
            case .err(let error): return .err(error)
            }
            let removed: RustResult<(), IoError> =
                switch Int32(type) {
                case Int32(DT_DIR), Int32(DT_UNKNOWN): removeTree(fd, child)
                default: unlinked(fd, child, 0)
                }
            if case .err(let error) = removed, !missing(error) { return removed }
        }
        return .ok(())
    }

    /// `remove_dir_all`: a link removed itself, and a directory with all it holds.
    static func removeAll(_ path: [UInt8]) -> RustResult<(), IoError> {
        if path.contains(0) { return .err(Env.interiorNul()) }
        switch FsMetadata.of(.path(path, follow: false)) {
        case .ok(let found) where found.fileType.masked == FsModes.symlink: return Fs.unlinkPath(path)
        case .ok: return removeTree(nil, path)
        case .err(let error): return .err(error)
        }
    }
}

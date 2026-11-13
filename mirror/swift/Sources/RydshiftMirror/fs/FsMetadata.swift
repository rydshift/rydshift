#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// The creation time `stat` gave of a file, or why there is none.
enum FsBirth {
    case known(Timespec)
    case unavailable(Swift.String)
}

/// `fs::Metadata`: what `stat` gave, each field as Rust's `MetadataExt` widens it.
public struct FsMetadata {
    let dev: UInt64
    let ino: UInt64
    /// The whole of the mode, as the system's `mode_t` holds it.
    let mode: UInt32
    let nlink: UInt64
    let uid: UInt32
    let gid: UInt32
    let rdev: UInt64
    let size: Int64
    let blksize: Int64
    let blocks: Int64
    let accessed: Timespec
    let modified: Timespec
    let changed: Timespec
    let birth: FsBirth
}

/// `fs::FileType`: the type bits of a mode.
public struct FsFileType {
    let mode: UInt32

    var masked: UInt32 { mode & FsModes.typeMask }
}

/// `fs::Permissions`: the whole of a mode, its type bits included.
public struct FsPermissions {
    var mode: UInt32
}

/// The bits of a mode, as Rust's Unix library reads them.
enum FsModes {
    #if canImport(Darwin)
        /// Darwin's `mode_t` is 16 bits.
        static let width: UInt32 = 0xFFFF
    #else
        static let width: UInt32 = 0xFFFF_FFFF
    #endif

    static let typeMask: UInt32 = 0o170000
    static let directory: UInt32 = 0o040000
    static let characterDevice: UInt32 = 0o020000
    static let blockDevice: UInt32 = 0o060000
    static let regular: UInt32 = 0o100000
    static let symlink: UInt32 = 0o120000
    static let socket: UInt32 = 0o140000
    static let fifo: UInt32 = 0o010000

    /// `value` as the system's `mode_t` holds it, as `mode as mode_t` narrows it.
    static func narrowed(_ value: UInt32) -> UInt32 { value & width }

    /// `Mode`'s `Debug`: `0o` and six octal digits, then, for a type `ls -l` names, its letter and
    /// each triple of permissions in parentheses.
    static func debug(_ mode: UInt32, _ formatter: Formatter) throws(Panic) -> FmtResult {
        var octal = Swift.String(mode, radix: 8)
        while octal.count < 6 { octal = "0" + octal }
        var text = "0o" + octal
        let kinds: [UInt32: Swift.String] = [
            directory: "d", blockDevice: "b", characterDevice: "c", symlink: "l", fifo: "p", regular: "-",
        ]
        if let kind = kinds[mode & typeMask] {
            let bit = { (mask: UInt32, letter: Swift.String) -> Swift.String in mode & mask != 0 ? letter : "-" }
            let special = { (executable: UInt32, set: UInt32, shown: Swift.String, hidden: Swift.String) -> Swift.String in
                mode & executable != 0 ? (mode & set != 0 ? shown : "x") : (mode & set != 0 ? hidden : "-")
            }
            let otherExecutable = mode & 0o001 != 0
            let other =
                kind == "d" && mode & 0o1000 != 0 ? (otherExecutable ? "t" : "T") : (otherExecutable ? "x" : "-")
            text += " (" + kind + bit(0o400, "r") + bit(0o200, "w") + special(0o100, 0o4000, "s", "S")
            text += bit(0o040, "r") + bit(0o020, "w") + special(0o010, 0o2000, "s", "S")
            text += bit(0o004, "r") + bit(0o002, "w") + other + ")"
        }
        return try formatter.writeStr(Str(bytes: Swift.Array(text.utf8)[...]))
    }
}

/// How `stat` reaches a file: by its path, following a link or not, by its descriptor, or by its
/// name in the directory a descriptor holds, without following a link.
enum FsStatted {
    case path([UInt8], follow: Swift.Bool)
    case descriptor(Int32)
    case entry(Int32, [UInt8])
}

extension FsMetadata {
    /// What `stat`, `lstat` or `fstat` gives of `reached`.
    static func of(_ reached: FsStatted) -> RustResult<FsMetadata, IoError> {
        #if canImport(Darwin)
            var buffer = stat()
            let result: Int32
            switch reached {
            case .path(let bytes, let follow):
                if bytes.contains(0) { return .err(Env.interiorNul()) }
                result = Env.withCString(bytes) { (path: UnsafePointer<CChar>) -> Int32 in
                    follow ? stat(path, &buffer) : lstat(path, &buffer)
                }
            case .descriptor(let fd):
                result = fstat(fd, &buffer)
            case .entry(let directory, let name):
                result = Env.withCString(name) { (path: UnsafePointer<CChar>) -> Int32 in
                    fstatat(directory, path, &buffer, AT_SYMLINK_NOFOLLOW)
                }
            }
            if result != 0 { return .err(IoError(code: errno)) }
            return .ok(FsMetadata(
                dev: UInt64(bitPattern: Int64(buffer.st_dev)),
                ino: buffer.st_ino,
                mode: UInt32(buffer.st_mode),
                nlink: UInt64(buffer.st_nlink),
                uid: buffer.st_uid,
                gid: buffer.st_gid,
                rdev: UInt64(bitPattern: Int64(buffer.st_rdev)),
                size: buffer.st_size,
                blksize: Int64(buffer.st_blksize),
                blocks: buffer.st_blocks,
                accessed: timespecOf(buffer.st_atimespec),
                modified: timespecOf(buffer.st_mtimespec),
                changed: timespecOf(buffer.st_ctimespec),
                birth: .known(timespecOf(buffer.st_birthtimespec))))
        #else
            var buffer = statx()
            let mask = UInt32(STATX_BASIC_STATS) | UInt32(STATX_BTIME)
            let result: Int32
            switch reached {
            case .path(let bytes, let follow):
                if bytes.contains(0) { return .err(Env.interiorNul()) }
                let flags = follow ? Int32(0) : AT_SYMLINK_NOFOLLOW
                result = Env.withCString(bytes) { (path: UnsafePointer<CChar>) -> Int32 in
                    statx(AT_FDCWD, path, flags | AT_STATX_SYNC_AS_STAT, mask, &buffer)
                }
            case .descriptor(let fd):
                result = statx(fd, "", AT_EMPTY_PATH | AT_STATX_SYNC_AS_STAT, mask, &buffer)
            case .entry(let directory, let name):
                result = Env.withCString(name) { (path: UnsafePointer<CChar>) -> Int32 in
                    statx(directory, path, AT_SYMLINK_NOFOLLOW | AT_STATX_SYNC_AS_STAT, mask, &buffer)
                }
            }
            if result != 0 { return .err(IoError(code: errno)) }
            let birth: FsBirth =
                buffer.stx_mask & UInt32(STATX_BTIME) != 0
                ? .known(Timespec(seconds: buffer.stx_btime.tv_sec, nanos: buffer.stx_btime.tv_nsec))
                : .unavailable("creation time is not available for the filesystem")
            return .ok(FsMetadata(
                dev: device(buffer.stx_dev_major, buffer.stx_dev_minor),
                ino: buffer.stx_ino,
                mode: UInt32(buffer.stx_mode),
                nlink: UInt64(buffer.stx_nlink),
                uid: buffer.stx_uid,
                gid: buffer.stx_gid,
                rdev: device(buffer.stx_rdev_major, buffer.stx_rdev_minor),
                size: Int64(bitPattern: buffer.stx_size),
                blksize: Int64(buffer.stx_blksize),
                blocks: Int64(bitPattern: buffer.stx_blocks),
                accessed: Timespec(seconds: buffer.stx_atime.tv_sec, nanos: buffer.stx_atime.tv_nsec),
                modified: Timespec(seconds: buffer.stx_mtime.tv_sec, nanos: buffer.stx_mtime.tv_nsec),
                changed: Timespec(seconds: buffer.stx_ctime.tv_sec, nanos: buffer.stx_ctime.tv_nsec),
                birth: birth))
        #endif
    }

    #if canImport(Darwin)
        static func timespecOf(_ time: timespec) -> Timespec {
            Timespec(seconds: Int64(time.tv_sec), nanos: UInt32(time.tv_nsec))
        }
    #else
        /// glibc's `makedev`.
        static func device(_ major: UInt32, _ minor: UInt32) -> UInt64 {
            let major = UInt64(major)
            let minor = UInt64(minor)
            return ((major & 0xFFFF_F000) << 32) | ((major & 0xFFF) << 8) | ((minor & 0xFFFF_FF00) << 12) | (minor & 0xFF)
        }
    #endif

    var fileType: FsFileType { FsFileType(mode: mode) }
    var permissions: FsPermissions { FsPermissions(mode: mode) }
    var len: UInt64 { UInt64(bitPattern: size) }

    var created: RustResult<SystemTime, IoError> {
        switch birth {
        case .known(let time): return .ok(SystemTime(time: time))
        case .unavailable(let message): return .err(IoError(kind: "Unsupported", message: message))
        }
    }
}

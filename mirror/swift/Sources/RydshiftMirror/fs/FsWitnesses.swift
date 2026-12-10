#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// The witnesses of `std::fs`'s types, each written as Rust's library writes or derives it.

func debugBool(_ value: Swift.Bool) -> DynDebug {
    DynDebug { (formatter: Formatter) throws(Panic) -> FmtResult in try Boolean.Display.fmt(value, formatter) }
}

func debugMode(_ mode: UInt32) -> DynDebug {
    DynDebug { (formatter: Formatter) throws(Panic) -> FmtResult in try FsModes.debug(mode, formatter) }
}

func debugTime(_ time: SystemTime?) -> DynDebug {
    DynDebug { (formatter: Formatter) throws(Panic) -> FmtResult in
        guard let time else { return try formatter.writeStr(Str("None")) }
        return try Formatter.debugTuple(formatter, Str("Some"), [
            DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in try SystemTime.Debug.fmt(time, inner) }
        ])
    }
}

/// The path the system says a descriptor reaches, as `get_path_from_fd` asks it.
func descriptorPath(_ fd: Int32) -> [UInt8]? {
    #if canImport(Darwin)
        var buffer = [CChar](repeating: 0, count: Swift.Int(PATH_MAX))
        if fcntl(fd, F_GETPATH, &buffer) == -1 { return nil }
        return buffer.prefix { value in value != 0 }.map { (character: CChar) in UInt8(bitPattern: character) }
    #else
        guard case .ok(let target) = Fs.readLink(OsStrs.made(Swift.Array("/proc/self/fd/\(fd)".utf8))) else { return nil }
        return target.elements
    #endif
}

extension FsFile {
    /// `File { fd, path, read, write }`, as `debug_path_fd` writes it: a path or a mode the system
    /// does not give left out.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: FsFile, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let built = try formatter.debugStruct(Str("File"))
            _ = try built.field("fd", DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                try Integer<Int32>.Debug.fmt(value.fd, inner)
            })
            if let path = descriptorPath(value.fd) {
                _ = try built.field("path", DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                    try PathText.debug(path[...], inner)
                })
            }
            let mode = fcntl(value.fd, F_GETFL)
            let access: (Swift.Bool, Swift.Bool)? =
                mode == -1
                ? nil
                : [O_RDONLY: (true, false), O_RDWR: (true, true), O_WRONLY: (false, true)][mode & O_ACCMODE]
            if let (read, write) = access {
                _ = try built.field("read", debugBool(read))
                _ = try built.field("write", debugBool(write))
            }
            return try built.finish()
        }
    }

    /// `Read` of a file and of a shared one: what the system reads at the descriptor's offset.
    public enum IoRead: IoReadWitness {
        public typealias Value = FsFile

        public static func read(_ reader: MutRef<FsFile>, _ buf: MutSlice<UInt8>) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            reader.value.read(buf)
        }

        /// Read into the cursor as it is, which stays as initialized as it was.
        public static func readBuf(_ reader: MutRef<FsFile>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            reader.value.read(buf)
        }

        /// `readv` of the first `max_iov` buffers: one read of what they hold, laid into each in turn.
        public static func readVectored(_ reader: MutRef<FsFile>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            let held = (0..<Swift.min(buffers.count, RawStream.maxIov)).map { value in buffers[value] }
            let total = held.reduce(0) { value, other in value + other.count }
            let whole = Vec<UInt8>(elements: [UInt8](repeating: 0, count: total), growth: .bytes, cap: Swift.UInt(total))
            let read = reader.value.read(MutSlice(vector: whole))
            guard case .ok(let count) = read else { return read }
            var taken = 0
            for buffer in held where taken < Swift.Int(count) {
                let part = Swift.min(buffer.count, Swift.Int(count) - taken)
                for index in 0..<part { buffer[index] = whole.elements[taken + index] }
                taken += part
            }
            return read
        }

        public static func isReadVectored(_ reader: FsFile) -> Swift.Bool { true }

        /// `read_to_end`, with room reserved for what is left of the file past its position.
        public static func readToEnd(_ reader: MutRef<FsFile>, _ buf: Vec<UInt8>) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            let size = reader.value.capacityRequired
            if case .err = buf.tryReserve(Swift.UInt(size ?? 0)) { return .err(IoError.fromKind("OutOfMemory")) }
            return try IoReads.defaultReadToEnd(Self.self, reader, buf, sizeHint: size)
        }

        public static func readToString(_ reader: MutRef<FsFile>, _ buf: RustString) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            let size = reader.value.capacityRequired
            if case .err = buf.tryReserve(Swift.UInt(size ?? 0)) { return .err(IoError.fromKind("OutOfMemory")) }
            return try IoReads.appendToString(buf) { (bytes: Vec<UInt8>) throws(Panic) in
                try IoReads.defaultReadToEnd(Self.self, reader, bytes, sizeHint: size)
            }
        }
    }

    /// `Write` of a file and of a shared one: what the system writes, nothing buffered to flush.
    public enum IoWrite: IoWriteWitness {
        public typealias Value = FsFile

        public static func write(_ writer: MutRef<FsFile>, _ bytes: ArraySlice<UInt8>) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            writer.value.write(bytes)
        }

        /// `writev` of the first `max_iov` buffers, one write of what they hold.
        public static func writeVectored(_ writer: MutRef<FsFile>, _ buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            writer.value.write(ArraySlice(buffers.prefix(RawStream.maxIov).joined()))
        }

        public static func isWriteVectored(_ writer: FsFile) -> Swift.Bool { true }

        public static func flush(_ writer: MutRef<FsFile>) throws(Panic) -> RustResult<(), IoError> { .ok(()) }
    }

    public enum Seek: IoSeekWitness {
        public typealias Value = FsFile

        public static func seek(_ stream: MutRef<FsFile>, _ from: SeekFrom) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
            stream.value.seek(from)
        }
    }
}

extension FsOpenOptions {
    /// `OpenOptions(OpenOptions { .. })`: the library's tuple of the system's options.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: FsOpenOptions, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let inner = DynDebug { (written: Formatter) throws(Panic) -> FmtResult in
                try Formatter.debugStruct(written, Str("OpenOptions"), [
                    (Str("read"), debugBool(value.read)), (Str("write"), debugBool(value.write)),
                    (Str("append"), debugBool(value.append)), (Str("truncate"), debugBool(value.truncate)),
                    (Str("create"), debugBool(value.create)), (Str("create_new"), debugBool(value.createNew)),
                    (Str("custom_flags"), DynDebug { (flags: Formatter) throws(Panic) -> FmtResult in
                        try Integer<Int32>.Debug.fmt(value.customFlags, flags)
                    }),
                    (Str("mode"), debugMode(FsModes.narrowed(value.mode))),
                ])
            }
            return try Formatter.debugTuple(formatter, Str("OpenOptions"), [inner])
        }
    }

    public typealias Clone = Copied<FsOpenOptions>
}

extension FsMetadata {
    /// Its type, permissions and length, and each time it can read.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: FsMetadata, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let time = { (held: Timespec) -> DynDebug in
                DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in try SystemTime.Debug.fmt(SystemTime(time: held), inner) }
            }
            var fields: [(Str, DynDebug)] = [
                (Str("file_type"), DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in try FsFileType.Debug.fmt(value.fileType, inner) }),
                (Str("permissions"), DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in try FsPermissions.Debug.fmt(value.permissions, inner) }),
                (Str("len"), DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in try Integer<Swift.UInt64>.Debug.fmt(value.len, inner) }),
                (Str("modified"), time(value.modified)),
                (Str("accessed"), time(value.accessed)),
            ]
            if case .known(let created) = value.birth { fields.append((Str("created"), time(created))) }
            let built = try formatter.debugStruct(Str("Metadata"))
            for (name, field) in fields { _ = try built.field(name, field) }
            return try built.finishNonExhaustive()
        }
    }

    public typealias Clone = Copied<FsMetadata>
}

extension FsFileType {
    public enum Debug: DebugWitness {
        public static func fmt(_ value: FsFileType, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let built = try formatter.debugStruct(Str("FileType"))
            _ = try built.field("is_file", debugBool(value.masked == FsModes.regular))
            _ = try built.field("is_dir", debugBool(value.masked == FsModes.directory))
            _ = try built.field("is_symlink", debugBool(value.masked == FsModes.symlink))
            return try built.finishNonExhaustive()
        }
    }

    public typealias Clone = Copied<FsFileType>
    public typealias Copy = Copied<FsFileType>

    /// Its type bits compared, as the system's `FileType` compares them.
    public enum PartialEq: PartialEqWitness {
        public typealias Value = FsFileType
        public typealias Other = FsFileType
        public static var isEq: Swift.Bool { true }

        public static func eq(_ value: FsFileType, _ other: FsFileType, at location: Location) throws(Panic) -> Swift.Bool {
            value.masked == other.masked
        }
    }

    /// Its type bits hashed as the system's `mode_t`, 16 bits on Darwin.
    public enum Hash: HashWitness {
        public typealias Value = FsFileType

        public static func hash<State, Hashing: HasherWitness>(
            _ value: FsFileType, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            if FsModes.width == 0xFFFF {
                try Hashing.writeU16(state, UInt16(truncatingIfNeeded: value.masked))
            } else {
                try Hashing.writeU32(state, value.masked)
            }
        }
    }
}

extension FsPermissions {
    /// `Permissions(FilePermissions { mode })`.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: FsPermissions, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let inner = DynDebug { (written: Formatter) throws(Panic) -> FmtResult in
                try Formatter.debugStruct(written, Str("FilePermissions"), [(Str("mode"), debugMode(value.mode))])
            }
            return try Formatter.debugTuple(formatter, Str("Permissions"), [inner])
        }
    }

    public typealias Clone = Copied<FsPermissions>

    public enum PartialEq: PartialEqWitness {
        public typealias Value = FsPermissions
        public typealias Other = FsPermissions
        public static var isEq: Swift.Bool { true }

        public static func eq(_ value: FsPermissions, _ other: FsPermissions, at location: Location) throws(Panic) -> Swift.Bool {
            value.mode == other.mode
        }
    }
}

extension FsDirEntry {
    /// `DirEntry(path)`.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: FsDirEntry, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let path = try value.path()
            return try Formatter.debugTuple(formatter, Str("DirEntry"), [debugText(path)])
        }
    }
}

extension FsReadDir {
    /// `ReadDir(root)`: the path it was opened at.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: FsReadDir, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugTuple(formatter, Str("ReadDir"), [debugText(value.root)])
        }
    }
}

extension FsDirBuilder {
    /// `DirBuilder { inner: DirBuilder { mode }, recursive }`.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: FsDirBuilder, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let inner = DynDebug { (written: Formatter) throws(Panic) -> FmtResult in
                try Formatter.debugStruct(written, Str("DirBuilder"), [(Str("mode"), debugMode(FsModes.narrowed(value.mode)))])
            }
            return try Formatter.debugStruct(formatter, Str("DirBuilder"), [
                (Str("inner"), inner), (Str("recursive"), debugBool(value.recursive)),
            ])
        }
    }
}

extension FsFileTimes {
    /// `FileTimes(FileTimes { accessed, modified })`, and on Darwin the creation time it never sets.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: FsFileTimes, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let inner = DynDebug { (written: Formatter) throws(Panic) -> FmtResult in
                var fields: [(Str, DynDebug)] = [
                    (Str("accessed"), debugTime(value.accessed)), (Str("modified"), debugTime(value.modified)),
                ]
                #if canImport(Darwin)
                    fields.append((Str("created"), debugTime(nil)))
                #endif
                return try Formatter.debugStruct(written, Str("FileTimes"), fields)
            }
            return try Formatter.debugTuple(formatter, Str("FileTimes"), [inner])
        }
    }

    public typealias Clone = Copied<FsFileTimes>
    public typealias Copy = Copied<FsFileTimes>

    public enum Default: DefaultWitness {
        public static func `default`() throws(Panic) -> FsFileTimes { FsFileTimes() }
    }
}

extension FsTryLockError {
    /// The error's own `Debug`, and `WouldBlock` as the text `"WouldBlock"` writes by its `Debug`.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: FsTryLockError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .Error(let error): return try IoError.Debug.fmt(error, formatter)
            case .WouldBlock: return try Str.Debug.fmt(Str("WouldBlock"), formatter)
            }
        }
    }

    public enum Display: DisplayWitness {
        public static func fmt(_ value: FsTryLockError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let text: StaticString =
                switch value {
                case .Error: "lock acquisition failed due to I/O error"
                case .WouldBlock: "lock acquisition failed because the operation would block"
                }
            return try Str.Display.fmt(Str(text), formatter)
        }
    }

    /// `Error`, named apart from the variant `Error`, which the enum's case takes.
    public enum ErrorImpl: ErrorWitness {
        public typealias Bound0 = Debug
        public typealias Bound1 = Display
    }
}

#if canImport(Darwin)
    import Darwin
    import MachO
#elseif canImport(Glibc)
    import Glibc
#endif

/// `env::VarError`: no such variable, or the value of one that is not UTF-8.
public enum VarError {
    case NotPresent
    case NotUnicode(Vec<UInt8>)

    public var variant: Swift.Int {
        switch self {
        case .NotPresent: 0
        case .NotUnicode: 1
        }
    }

    /// What a pattern of `NotUnicode` binds, read, and written through a `ref mut` binding.
    public var notUnicodeValue: Vec<UInt8> {
        get {
            guard case .NotUnicode(let value) = self else { fatalError("rydshift: the value of a `VarError` of none") }
            return value
        }
        set {
            guard case .NotUnicode = self else { fatalError("rydshift: the value of a `VarError` of none") }
            self = .NotUnicode(newValue)
        }
    }
}

/// `env::JoinPathsError`, which holds nothing.
public struct JoinPathsError: Equatable {}

/// `std::env` as Rust's Unix library runs it: the process's own arguments, environment and
/// directories, each copied into a vector of exactly its room as Rust copies it.
public enum Env {
    /// The separator of a list of paths, `PATH_SEPARATOR`.
    static let separator = UInt8(ascii: ":")
    static let equals = UInt8(ascii: "=")

    /// `run_with_cstr`'s refusal of text that holds a NUL byte.
    static func interiorNul() -> IoError {
        IoError(kind: "InvalidInput", message: "file name contained an unexpected NUL byte")
    }

    /// `bytes`, which hold no NUL, as the C string the system reads, handed to `body`.
    static func withCString<Result>(_ bytes: [UInt8], _ body: (UnsafePointer<CChar>) -> Result) -> Result {
        (bytes + [0]).withUnsafeBufferPointer { (buffer: UnsafeBufferPointer<UInt8>) -> Result in
            buffer.withMemoryRebound(to: CChar.self) { (characters: UnsafeBufferPointer<CChar>) -> Result in
                guard let start = characters.baseAddress else { fatalError("rydshift: a C string of no storage") }
                return body(start)
            }
        }
    }

    /// The bytes a C string holds, before its NUL.
    static func bytes(_ text: UnsafePointer<CChar>) -> [UInt8] {
        Swift.Array(UnsafeBufferPointer(start: text, count: strlen(text))).map { (character: CChar) in
            UInt8(bitPattern: character)
        }
    }

    // MARK: Arguments and variables

    public static func argsOs() -> EnvArgsOs {
        let count = Swift.Int(CommandLine.argc)
        var given: [Vec<UInt8>] = []
        for index in 0..<count {
            guard let argument = CommandLine.unsafeArgv[index] else { continue }
            given.append(OsStrs.made(bytes(argument)))
        }
        return EnvArgsOs(given)
    }

    public static func args() -> EnvArgs { EnvArgs(argsOs()) }

    /// The environment as the system holds it, each entry split at its first `=` past its first
    /// byte, as glibc splits it; an entry without one is skipped.
    public static func varsOs() -> EnvVarsOs {
        EnvVarsOs(pairs().map { (key: [UInt8], value: [UInt8]) in (OsStrs.made(key), OsStrs.made(value)) })
    }

    /// Each entry of the environment, as `varsOs` splits it.
    static func pairs() -> [([UInt8], [UInt8])] {
        var entries: [([UInt8], [UInt8])] = []
        var cursor: UnsafeMutablePointer<UnsafeMutablePointer<CChar>?> = environ
        while let entry = cursor.pointee {
            let text = bytes(entry)
            if !text.isEmpty, let split = text.dropFirst().firstIndex(of: equals) {
                entries.append((Swift.Array(text[..<split]), Swift.Array(text[(split + 1)...])))
            }
            cursor = cursor.advanced(by: 1)
        }
        return entries
    }

    public static func vars() -> EnvVars { EnvVars(varsOs()) }

    /// `env::var_os`: the value, copied, where the variable is set.
    public static func variableOs(_ key: Vec<UInt8>) -> Vec<UInt8>? {
        if key.elements.contains(0) { return nil }
        return withCString(key.elements) { (name: UnsafePointer<CChar>) -> Vec<UInt8>? in
            getenv(name).map { (value: UnsafeMutablePointer<CChar>) in OsStrs.made(bytes(value)) }
        }
    }

    /// `env::var`: the value as a string, or why there is none.
    public static func variable(_ key: Vec<UInt8>) -> RustResult<RustString, VarError> {
        guard let value = variableOs(key) else { return .err(.NotPresent) }
        switch OsStrs.intoString(value) {
        case .ok(let text): return .ok(text)
        case .err(let bytes): return .err(.NotUnicode(bytes))
        }
    }

    /// What the system refuses a name for, as `setenv` and `unsetenv` refuse it.
    static func refused(_ key: [UInt8]) -> IoError? {
        if key.contains(0) { return interiorNul() }
        if key.isEmpty || key.contains(equals) { return IoError(code: EINVAL) }
        return nil
    }

    /// The panic message of a refusal, each text written by its `Debug`.
    static func refusal(_ prefix: StaticString, _ texts: [Vec<UInt8>], _ error: IoError) throws(Panic) -> Str {
        let shown = ByteSink()
        let formatter = Formatter(shown)
        _ = try formatter.writeStr(Str(prefix))
        for (index, text) in texts.enumerated() {
            let opening: StaticString = index == 0 ? "`" : "` to `"
            _ = try formatter.writeStr(Str(opening))
            _ = try PathText.debug(text.elements[...], formatter)
        }
        _ = try formatter.writeStr(Str("`: "))
        _ = try IoError.Display.fmt(error, formatter)
        return Str(bytes: shown.bytes[...])
    }

    /// `env::set_var`, which panics where the system refuses the name or the value.
    public static func setVariable(_ key: Vec<UInt8>, _ value: Vec<UInt8>) throws(Panic) {
        var error = refused(key.elements) ?? (value.elements.contains(0) ? interiorNul() : nil)
        if error == nil {
            let result = withCString(key.elements) { (name: UnsafePointer<CChar>) -> Int32 in
                withCString(value.elements) { (written: UnsafePointer<CChar>) -> Int32 in setenv(name, written, 1) }
            }
            if result != 0 { error = IoError(code: errno) }
        }
        if let error {
            try Panics.raise(
                displayed: try refusal("failed to set environment variable ", [key, value], error),
                at: StdLocations.current.library.envSetVar)
        }
    }

    /// `env::remove_var`, which panics where the system refuses the name.
    public static func removeVariable(_ key: Vec<UInt8>) throws(Panic) {
        var error = refused(key.elements)
        if error == nil {
            let result = withCString(key.elements) { (name: UnsafePointer<CChar>) -> Int32 in unsetenv(name) }
            if result != 0 { error = IoError(code: errno) }
        }
        if let error {
            try Panics.raise(
                displayed: try refusal("failed to remove environment variable ", [key], error),
                at: StdLocations.current.library.envRemoveVar)
        }
    }

    // MARK: Directories

    /// `env::current_dir`: `getcwd` into a buffer that grows until it holds the directory, then
    /// shrunk to exactly it.
    public static func currentDir() -> RustResult<Vec<UInt8>, IoError> {
        var capacity = 512
        while true {
            var buffer = [CChar](repeating: 0, count: capacity)
            if getcwd(&buffer, capacity) != nil {
                return .ok(OsStrs.made(buffer.prefix { value in value != 0 }.map { value in UInt8(bitPattern: value) }))
            }
            let code = errno
            if code != ERANGE { return .err(IoError(code: code)) }
            capacity += 1
        }
    }

    /// `env::set_current_dir`.
    public static func setCurrentDir(_ path: Vec<UInt8>) -> RustResult<(), IoError> {
        if path.elements.contains(0) { return .err(interiorNul()) }
        let result = withCString(path.elements) { (name: UnsafePointer<CChar>) -> Int32 in chdir(name) }
        return result == 0 ? .ok(()) : .err(IoError(code: errno))
    }

    /// `env::current_exe`: the executable's path, canonical.
    public static func currentExe() -> RustResult<Vec<UInt8>, IoError> {
        #if canImport(Darwin)
            var size: UInt32 = 0
            _ = _NSGetExecutablePath(nil, &size)
            var buffer = [CChar](repeating: 0, count: Swift.Int(size))
            guard _NSGetExecutablePath(&buffer, &size) == 0 else { return .err(IoError(code: errno)) }
            guard let resolved = realpath(buffer, nil) else { return .err(IoError(code: errno)) }
        #else
            guard let resolved = realpath("/proc/self/exe", nil) else { return .err(IoError(code: errno)) }
        #endif
        defer { free(resolved) }
        return .ok(OsStrs.made(bytes(resolved)))
    }

    /// `env::home_dir`: `HOME` where it is set and not empty, and the account's otherwise.
    public static func homeDir() -> Vec<UInt8>? {
        if let home = variableOs(OsStrs.made(Swift.Array("HOME".utf8))), !home.elements.isEmpty { return home }
        var entry = passwd()
        var found: UnsafeMutablePointer<passwd>?
        var storage = [CChar](repeating: 0, count: 16384)
        guard getpwuid_r(getuid(), &entry, &storage, storage.count, &found) == 0, found != nil, let directory = entry.pw_dir else {
            return nil
        }
        return OsStrs.made(bytes(directory))
    }

    /// `env::temp_dir`: `TMPDIR` where it is set, and otherwise the user's temporary directory
    /// on Darwin, or `/tmp`.
    public static func tempDir() -> Vec<UInt8> {
        if let set = variableOs(OsStrs.made(Swift.Array("TMPDIR".utf8))) { return set }
        #if canImport(Darwin)
            let size = confstr(_CS_DARWIN_USER_TEMP_DIR, nil, 0)
            if size > 0 {
                var buffer = [CChar](repeating: 0, count: size)
                if confstr(_CS_DARWIN_USER_TEMP_DIR, &buffer, size) == size {
                    return OsStrs.made(buffer.prefix { value in value != 0 }.map { value in UInt8(bitPattern: value) })
                }
            }
        #endif
        return OsStrs.made(Swift.Array("/tmp".utf8))
    }

    // MARK: Lists of paths

    public static func splitPaths(_ unparsed: Vec<UInt8>) -> SplitPaths { SplitPaths(unparsed.elements[...]) }

    /// `env::join_paths`: each path `Viewed` reads of the items `Paths` makes of `paths`, after
    /// a separator but the first, in a vector grown as pushes grow it; an error at the first path
    /// that holds a separator. Each item is dropped by `Glue` once read, and the iterator, with
    /// what it has left, however it ends.
    public static func joinPaths<Paths: IntoIteratorWitness, Viewed: AsRefWitness, Glue: DropGlue>(
        _ paths: Paths.Value, _ iterable: Paths.Type, _ viewed: Viewed.Type, _ glue: Glue.Type
    ) throws(Panic) -> RustResult<Vec<UInt8>, JoinPathsError>
    where Viewed.Value == Paths.Item, Viewed.Target == Vec<UInt8>, Glue.Value == Paths.Item {
        var iterator = try Paths.intoIter(paths)
        let place = MutRef(get: { iterator }, set: { value in iterator = value })
        return try Panics.withCleanup({ () throws(Panic) -> RustResult<Vec<UInt8>, JoinPathsError> in
            let joined = OsStrs.new()
            var first = true
            while let item = try Paths.IntoIterBound0.next(place) {
                let path = try Panics.withCleanup({ () throws(Panic) -> Vec<UInt8> in try Viewed.asRef(item) }) {
                    () throws(Panic) in try Glue.drop(item)
                }
                if !first { try OsStrs.pushed(joined, [separator][...]) }
                first = false
                let holds = path.elements.contains(separator)
                if !holds { try OsStrs.pushed(joined, path.elements[...]) }
                if holds { return .err(JoinPathsError()) }
            }
            return .ok(joined)
        }) { () throws(Panic) in try Paths._dropIntoIter(iterator) }
    }
}

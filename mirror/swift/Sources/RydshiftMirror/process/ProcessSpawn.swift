#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif
import RydshiftSystem

/// Running a command to its end as Rust's Unix library does: through `posix_spawn`, its
/// streams duplicated onto the child's, the signal mask emptied and `SIGPIPE` set back to its
/// default. Where Rust forks to run `execvp` in the child, after the command set or removed
/// `PATH` for a program named without a path, the program is found here as `execvp` finds it.
enum Spawning {
    #if canImport(Darwin)
        typealias Actions = posix_spawn_file_actions_t?
        typealias Attributes = posix_spawnattr_t?
        static func emptyActions() -> Actions { nil }
        static func emptyAttributes() -> Attributes { nil }
        /// `_PATH_DEFPATH`, which `execvp` searches where `PATH` is not set.
        static let defaultPath = Swift.Array("/usr/bin:/bin".utf8)
    #else
        typealias Actions = posix_spawn_file_actions_t
        typealias Attributes = posix_spawnattr_t
        static func emptyActions() -> Actions { Actions() }
        static func emptyAttributes() -> Attributes { Attributes() }
        /// `_CS_PATH`, which `execvp` searches where `PATH` is not set.
        static let defaultPath = Swift.Array("/bin:/usr/bin".utf8)
    #endif

    /// A started child, and the ends of the pipes the parent holds.
    struct Child {
        let pid: pid_t
        var stdin: Int32?
        var stdout: Int32?
        var stderr: Int32?
    }

    /// `spawn`'s refusal of a command that was given text holding a NUL byte.
    static func sawNul() -> IoError {
        IoError(kind: "InvalidInput", message: "nul byte found in provided data")
    }

    /// `bytes` as a C string the caller frees.
    static func cString(_ bytes: [UInt8]) -> UnsafeMutablePointer<CChar> {
        let text = UnsafeMutablePointer<CChar>.allocate(capacity: bytes.count + 1)
        for (index, byte) in bytes.enumerated() { text[index] = CChar(bitPattern: byte) }
        text[bytes.count] = 0
        return text
    }

    /// `bytes`, a list of C strings ended by a null pointer, handed to `body` and freed after.
    static func withCStrings<Result>(
        _ list: [[UInt8]], _ body: ([UnsafeMutablePointer<CChar>?]) -> Result
    ) -> Result {
        let strings: [UnsafeMutablePointer<CChar>?] = list.map { (bytes: [UInt8]) in cString(bytes) } + [nil]
        defer { for string in strings { string?.deallocate() } }
        return body(strings)
    }

    /// A pipe whose ends close as a child is started, as `anon_pipe` makes it.
    static func anonPipe() -> RustResult<(read: Int32, write: Int32), IoError> {
        var ends: [Int32] = [0, 0]
        guard pipe(&ends) == 0 else { return .err(IoError(code: errno)) }
        for end in ends { _ = fcntl(end, F_SETFD, FD_CLOEXEC) }
        return .ok((ends[0], ends[1]))
    }

    /// What a stream opens: the descriptor the child is given, whether it was opened for the child
    /// alone and closes once it is started, and the one the parent keeps of a pipe.
    struct Opened {
        var child: Int32?
        var childs = true
        var parent: Int32?
    }

    /// The descriptors of a stream: `/dev/null` opened to read where the stream is read, and to
    /// write otherwise. One of the process's own standard numbers is duplicated, as another
    /// stream of the child's may take its place before it is read.
    static func opened(_ stdio: ProcessStdio, readable: Swift.Bool) -> RustResult<Opened, IoError> {
        switch stdio {
        case .inherit:
            return .ok(Opened())
        case .null:
            let descriptor = open("/dev/null", (readable ? O_RDONLY : O_WRONLY) | O_CLOEXEC)
            if descriptor < 0 { return .err(IoError(code: errno)) }
            return .ok(Opened(child: descriptor))
        case .piped:
            switch anonPipe() {
            case .ok(let ends):
                return .ok(readable ? Opened(child: ends.read, parent: ends.write) : Opened(child: ends.write, parent: ends.read))
            case .err(let error): return .err(error)
            }
        case .owned(let descriptor), .standard(let descriptor):
            if descriptor > STDERR_FILENO { return .ok(Opened(child: descriptor, childs: false)) }
            switch FsCalls.retried({ fcntl(descriptor, F_DUPFD_CLOEXEC, STDERR_FILENO + 1) }) {
            case .ok(let duplicate): return .ok(Opened(child: duplicate))
            case .err(let error): return .err(error)
            }
        }
    }

    /// Each entry of the `PATH` `execvp` searches for `program`, in turn, as a candidate path:
    /// an empty one is the program itself, found from where the child starts.
    static func candidates(_ program: [UInt8], _ path: [UInt8]) -> [[UInt8]] {
        path.split(separator: UInt8(ascii: ":"), omittingEmptySubsequences: false).map { (directory: ArraySlice<UInt8>) in
            directory.isEmpty ? program : Swift.Array(directory) + [UInt8(ascii: "/")] + program
        }
    }

    /// Starts the child of `command`, each stream it was not told otherwise of as `fallback`,
    /// and standard input as `stdin` where it was not told of it.
    static func spawn(_ command: ProcessCommand, fallback: ProcessStdio, stdin: ProcessStdio)
        -> RustResult<Child, IoError>
    {
        let environment: [[UInt8]]?
        switch captured(command) {
        case .ok(let made): environment = made
        case .err(let error): return .err(error)
        }
        var opened: [Opened] = []
        defer { for stream in opened where stream.childs { if let child = stream.child { _ = close(child) } } }
        switch streams(command, fallback: fallback, stdin: stdin) {
        case .ok(let made): opened = made
        case .err(let error): return .err(error)
        }
        let children = opened.map { (descriptors) in descriptors.child }
        let made = command.forks ? forked(command, environment, children) : started(command, environment, children)
        switch made {
        case .ok(let pid):
            return .ok(Child(pid: pid, stdin: opened[0].parent, stdout: opened[1].parent, stderr: opened[2].parent))
        case .err(let error):
            for descriptor in opened { if let parent = descriptor.parent { _ = close(parent) } }
            return .err(error)
        }
    }

    /// `capture_env`: the environment the child is given, where the command changes it, as
    /// `NAME=value` entries; or the refusal of text holding a NUL byte.
    static func captured(_ command: ProcessCommand) -> RustResult<[[UInt8]]?, IoError> {
        if command.unchanged { return command.sawNul ? .err(sawNul()) : .ok(nil) }
        let pairs = command.captured()
        if pairs.contains(where: { (key, value) in key.contains(0) || value.contains(0) }) { command.sawNul = true }
        if command.sawNul { return .err(sawNul()) }
        return .ok(pairs.map { (key, value) in key + [UInt8(ascii: "=")] + value })
    }

    /// `setup_io`: each stream opened, standard input first; where one fails, the pipes opened
    /// before it closed.
    static func streams(_ command: ProcessCommand, fallback: ProcessStdio, stdin: ProcessStdio) -> RustResult<[Opened], IoError> {
        var opened: [Opened] = []
        let streams = [command.stdin ?? stdin, command.stdout ?? fallback, command.stderr ?? fallback]
        for (index, stream) in streams.enumerated() {
            switch Self.opened(stream, readable: index == 0) {
            case .ok(let descriptors): opened.append(descriptors)
            case .err(let error):
                for descriptor in opened {
                    if let parent = descriptor.parent { _ = close(parent) }
                    if descriptor.childs, let child = descriptor.child { _ = close(child) }
                }
                return .err(error)
            }
        }
        return .ok(opened)
    }

    /// `posix_spawn` of the command with the streams `children` gives, by the path Rust finds
    /// its program by.
    static func started(_ command: ProcessCommand, _ environment: [[UInt8]]?, _ children: [Int32?])
        -> RustResult<pid_t, IoError>
    {
        let program = command.program
        var actions = emptyActions()
        var attributes = emptyAttributes()
        posix_spawn_file_actions_init(&actions)
        posix_spawnattr_init(&attributes)
        defer {
            posix_spawn_file_actions_destroy(&actions)
            posix_spawnattr_destroy(&attributes)
        }
        for (target, child) in children.enumerated() {
            if let child { posix_spawn_file_actions_adddup2(&actions, child, Int32(target)) }
        }
        if let cwd = command.cwd {
            #if os(iOS) || os(tvOS) || os(watchOS) || os(visionOS)
                _ = cwd
                return .err(IoError(code: ENOTSUP))
            #else
                let directory = cString(cwd)
                defer { directory.deallocate() }
                let failed = posix_spawn_file_actions_addchdir_np(&actions, directory)
                if failed != 0 { return .err(IoError(code: failed)) }
            #endif
        }
        var mask = sigset_t()
        sigemptyset(&mask)
        posix_spawnattr_setsigmask(&attributes, &mask)
        var defaults = sigset_t()
        sigemptyset(&defaults)
        sigaddset(&defaults, SIGPIPE)
        posix_spawnattr_setsigdefault(&attributes, &defaults)
        var flags = POSIX_SPAWN_SETSIGMASK | POSIX_SPAWN_SETSIGDEF
        if let pgroup = command.pgroup {
            flags |= POSIX_SPAWN_SETPGROUP
            posix_spawnattr_setpgroup(&attributes, pgroup)
        }
        #if os(Linux)
            if command.setsid { flags |= rydshift_spawn_setsid() }
        #endif
        posix_spawnattr_setflags(&attributes, Int16(flags))
        let bare = !program.contains(UInt8(ascii: "/"))
        var paths: [[UInt8]] = [program]
        if bare && command.changedPath {
            let pairs = command.captured()
            let path = pairs.first { (key, _) in key == Swift.Array("PATH".utf8) }?.1 ?? defaultPath
            paths = candidates(program, path)
        }
        #if canImport(Darwin)
            // Apple's `posix_spawn` starts a program a relative path names from a directory it
            // changes to, but answers that it found none; Rust starts it by `execvp` there.
            if !bare, program.first != UInt8(ascii: "/"), let cwd = command.cwd {
                paths = [cwd + [UInt8(ascii: "/")] + program]
            }
        #endif
        let searchedByHost = bare && !command.changedPath
        return withCStrings(command.argv) { (argv: [UnsafeMutablePointer<CChar>?]) in
            func run(_ envp: UnsafePointer<UnsafeMutablePointer<CChar>?>) -> RustResult<pid_t, IoError> {
                var refused = false
                var last: Int32 = ENOENT
                for path in paths {
                    let file = cString(path)
                    defer { file.deallocate() }
                    var pid = pid_t()
                    let failed = searchedByHost
                        ? posix_spawnp(&pid, file, &actions, &attributes, argv, envp)
                        : posix_spawn(&pid, file, &actions, &attributes, argv, envp)
                    if failed == 0 { return .ok(pid) }
                    last = failed
                    // `execvp` goes on past a file it may not run, or none, and ends at any other
                    // failure; it ends with `EACCES` where it met one it may not run.
                    switch failed {
                    case EACCES: refused = true
                    case ENOENT, ENOTDIR, ESTALE, ENODEV, ETIMEDOUT: continue
                    default: return .err(IoError(code: failed))
                    }
                }
                return .err(IoError(code: refused ? EACCES : last))
            }
            guard let environment else { return run(UnsafePointer(environ)) }
            return withCStrings(environment) { (envp: [UnsafeMutablePointer<CChar>?]) in
                envp.withUnsafeBufferPointer { (buffer) in
                    guard let start = buffer.baseAddress else { return .err(sawNul()) }
                    return run(start)
                }
            }
        }
    }
}

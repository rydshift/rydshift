#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif
import RydshiftSystem

/// A child started as Rust's Unix library starts one `posix_spawn` cannot: forked, and in the
/// child its streams duplicated, its identity, root, directory, process group and session set,
/// each closure `pre_exec` was handed run, and its program run by `execvp`. A failure there is
/// handed back through a pipe that closes as the program starts, as its error number and `NOEX`.
extension Spawning {
    static let footer: [UInt8] = Swift.Array("NOEX".utf8)

    static func forked(_ command: ProcessCommand, _ environment: [[UInt8]]?, _ children: [Int32?])
        -> RustResult<pid_t, IoError>
    {
        let ends: (read: Int32, write: Int32)
        switch anonPipe() {
        case .ok(let made): ends = made
        case .err(let error): return .err(error)
        }
        let pid = prepared(command, environment) { (strings: Prepared) -> pid_t in
            let pid = rydshift_fork()
            if pid != 0 { return pid }
            _ = close(ends.read)
            let number = UInt32(bitPattern: executed(command, strings, children))
            var message = (
                UInt8(truncatingIfNeeded: number >> 24), UInt8(truncatingIfNeeded: number >> 16),
                UInt8(truncatingIfNeeded: number >> 8), UInt8(truncatingIfNeeded: number),
                UInt8(ascii: "N"), UInt8(ascii: "O"), UInt8(ascii: "E"), UInt8(ascii: "X"))
            _ = withUnsafeBytes(of: &message) { (buffer: UnsafeRawBufferPointer) in write(ends.write, buffer.baseAddress, buffer.count) }
            _exit(1)
        }
        if pid == -1 {
            let failed = errno
            _ = close(ends.read)
            _ = close(ends.write)
            return .err(unforked(failed))
        }
        _ = close(ends.write)
        defer { _ = close(ends.read) }
        var bytes = [UInt8](repeating: 0, count: 8)
        while true {
            let count = bytes.withUnsafeMutableBytes { (buffer: UnsafeMutableRawBufferPointer) in
                read(ends.read, buffer.baseAddress, buffer.count)
            }
            if count == 0 { return .ok(pid) }
            if count < 0 && errno == EINTR { continue }
            _ = wait(pid)
            if count == 8 && Swift.Array(bytes[4...]) == footer {
                let number = bytes[..<4].reduce(UInt32(0)) { (held: UInt32, byte: UInt8) in held << 8 | UInt32(byte) }
                return .err(IoError(code: Int32(bitPattern: number)))
            }
            return .err(IoError(code: count < 0 ? errno : EIO))
        }
    }

    /// What `fork` failing gives: its error, or Rust's refusal where the platform forbids it.
    static func unforked(_ failed: Int32) -> IoError {
        #if os(tvOS) || os(watchOS)
            IoError(kind: "Unsupported", message: "`fork`+`exec`-based process spawning is not supported on this target")
        #else
            IoError(code: failed)
        #endif
    }

    /// The C strings and groups the child is handed, made before a fork, as a child of a process
    /// with threads cannot allocate.
    struct Prepared {
        let program: UnsafeMutablePointer<CChar>
        let argv: [UnsafeMutablePointer<CChar>?]
        let envp: [UnsafeMutablePointer<CChar>?]?
        let root: UnsafeMutablePointer<CChar>?
        let cwd: UnsafeMutablePointer<CChar>?
        let groups: [gid_t]?
    }

    static func prepared<Made>(_ command: ProcessCommand, _ environment: [[UInt8]]?, _ body: (Prepared) -> Made) -> Made {
        let program = cString(command.program)
        let root = command.chroot.map(cString)
        let cwd = command.cwd.map(cString)
        let groups = command.groups.map { (held: [UInt32]) in held.map { (group: UInt32) in gid_t(group) } }
        defer {
            program.deallocate()
            root?.deallocate()
            cwd?.deallocate()
        }
        return withCStrings(command.argv) { (argv: [UnsafeMutablePointer<CChar>?]) in
            guard let environment else {
                return body(Prepared(program: program, argv: argv, envp: nil, root: root, cwd: cwd, groups: groups))
            }
            return withCStrings(environment) { (envp: [UnsafeMutablePointer<CChar>?]) in
                body(Prepared(program: program, argv: argv, envp: envp, root: root, cwd: cwd, groups: groups))
            }
        }
    }

    /// `do_exec`, in the child or in this process for `exec`: the error number that kept the
    /// program from starting, as it never returns otherwise. It allocates nothing.
    static func executed(_ command: ProcessCommand, _ strings: Prepared, _ children: [Int32?]) -> Int32 {
        for (target, child) in children.enumerated() {
            guard let child else { continue }
            while dup2(child, Int32(target)) == -1 { if errno != EINTR { return errno } }
        }
        if let groups = strings.groups, setgroups(numericCast(groups.count), groups) == -1 { return errno }
        if let gid = command.gid, setgid(gid_t(gid)) == -1 { return errno }
        if let uid = command.uid {
            // Without groups of its own, a child of root keeps none it would have been given.
            if strings.groups == nil, setgroups(0, nil) == -1, errno != EPERM { return errno }
            if setuid(uid_t(uid)) == -1 { return errno }
        }
        if let root = strings.root, Glue.chroot(root) == -1 { return errno }
        if let cwd = strings.cwd, chdir(cwd) == -1 { return errno }
        if let pgroup = command.pgroup, setpgid(0, pgroup) == -1 { return errno }
        if command.setsid, Glue.setsid() == -1 { return errno }
        if rydshift_default_sigpipe() == -1 { return errno }
        for closure in command.closures {
            do throws(Panic) {
                if case .err(let error) = try closure.call() { return IoError.rawOsError(error) ?? EINVAL }
            } catch {
                // A panic in the child aborts it, as `always_abort` has it.
                abort()
            }
        }
        guard let envp = strings.envp else { return rydshift_execvp_in(strings.program, strings.argv, nil) }
        return rydshift_execvp_in(strings.program, strings.argv, envp)
    }

    private enum Glue {
        static func chroot(_ path: UnsafePointer<CChar>) -> Int32 {
            #if canImport(Darwin)
                Darwin.chroot(path)
            #else
                Glibc.chroot(path)
            #endif
        }

        static func setsid() -> Int32 {
            #if canImport(Darwin)
                Darwin.setsid()
            #else
                Glibc.setsid()
            #endif
        }
    }
}

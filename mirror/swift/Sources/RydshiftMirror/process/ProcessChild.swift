#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// A started child's process, and its status once it was waited for, which the system gives once.
public final class ProcessHandle: @unchecked Sendable {
    let pid: pid_t
    var status: ProcessExitStatus?

    init(_ pid: pid_t) { self.pid = pid }

    func wait() -> RustResult<ProcessExitStatus, IoError> {
        if let status { return .ok(status) }
        let waited = Spawning.wait(pid)
        if case .ok(let ended) = waited { status = ended }
        return waited
    }

    func tryWait() -> RustResult<ProcessExitStatus?, IoError> {
        if let status { return .ok(status) }
        let waited = Spawning.tryWait(pid)
        if case .ok(let ended) = waited { status = ended }
        return waited
    }

    /// A child that was waited for is gone, and its number may be another's: nothing is sent.
    func kill() -> RustResult<(), IoError> { signaled(SIGKILL) }

    /// `send_signal`: nothing where the child was waited for, as its number may be another's.
    func signaled(_ signal: Int32) -> RustResult<(), IoError> {
        if status != nil { return .ok(()) }
        #if canImport(Darwin)
            return FsCalls.unit(FsCalls.checked(Darwin.kill(pid, signal)))
        #else
            return FsCalls.unit(FsCalls.checked(Glibc.kill(pid, signal)))
        #endif
    }

    func groupSignaled(_ signal: Int32) -> RustResult<(), IoError> {
        if status != nil { return .ok(()) }
        return FsCalls.unit(FsCalls.checked(killpg(pid, signal)))
    }
}

/// `process::Child`: the program's end of each stream it piped, and the child.
public struct ProcessChild: Sendable {
    public var stdin: ProcessChildStdin?
    public var stdout: ProcessChildStdout?
    public var stderr: ProcessChildStderr?
    let handle: ProcessHandle

    /// The drop: each pipe left closes, and the child runs on.
    public func drop() throws(Panic) {
        for descriptor in [stdin?.fd, stdout?.fd, stderr?.fd] { if let descriptor { _ = close(descriptor) } }
    }

    public enum Debug: DebugWitness {
        public static func fmt(_ value: ProcessChild, _ formatter: Formatter) throws(Panic) -> FmtResult {
            func shown<Pipe: ProcessPipe>(_ pipe: Pipe?) -> DynDebug {
                DynDebug { (inner: Formatter) throws(Panic) in
                    guard let pipe else { return try inner.written("None") }
                    return try Formatter.debugTuple(
                        inner, Str("Some"), [DynDebug { (held: Formatter) throws(Panic) in try ProcessPipeDebug<Pipe>.fmt(pipe, held) }])
                }
            }
            let built = try formatter.debugStruct(Str("Child"))
            _ = try built.field("stdin", shown(value.stdin))
            _ = try built.field("stdout", shown(value.stdout))
            _ = try built.field("stderr", shown(value.stderr))
            return try built.finishNonExhaustive()
        }
    }
}

extension Process {
    /// `spawn`: every stream inherited unless told otherwise.
    public static func commandSpawn(_ command: MutRef<ProcessCommand>) -> RustResult<ProcessChild, IoError> {
        switch Spawning.spawn(command.value, fallback: .inherit, stdin: .inherit) {
        case .err(let error): return .err(error)
        case .ok(let child):
            return .ok(
                ProcessChild(
                    stdin: child.stdin.map { (fd) in ProcessChildStdin(fd: fd) },
                    stdout: child.stdout.map { (fd) in ProcessChildStdout(fd: fd) },
                    stderr: child.stderr.map { (fd) in ProcessChildStderr(fd: fd) },
                    handle: ProcessHandle(child.pid)))
        }
    }

    public static func childId(_ child: ProcessChild) -> UInt32 { UInt32(bitPattern: child.handle.pid) }

    public static func childKill(_ child: MutRef<ProcessChild>) -> RustResult<(), IoError> { child.value.handle.kill() }

    public static func childSendSignal(_ child: ProcessChild, _ signal: Int32) -> RustResult<(), IoError> {
        child.handle.signaled(signal)
    }

    public static func childSendProcessGroupSignal(_ child: ProcessChild, _ signal: Int32) -> RustResult<(), IoError> {
        child.handle.groupSignaled(signal)
    }

    public static func childKillProcessGroup(_ child: MutRef<ProcessChild>) -> RustResult<(), IoError> {
        child.value.handle.groupSignaled(SIGKILL)
    }

    /// `wait`: the child's input closes first, so that a child that reads it to its end ends.
    public static func childWait(_ child: MutRef<ProcessChild>) -> RustResult<ProcessExitStatus, IoError> {
        if let stdin = child.value.stdin { _ = close(stdin.fd) }
        child.value.stdin = nil
        return child.value.handle.wait()
    }

    public static func childTryWait(_ child: MutRef<ProcessChild>) -> RustResult<ProcessExitStatus?, IoError> {
        child.value.handle.tryWait()
    }

    /// `wait_with_output`: each pipe left in the child read to its end, then its status.
    public static func childWaitWithOutput(_ child: ProcessChild) throws(Panic) -> RustResult<ProcessOutput, IoError> {
        if let stdin = child.stdin { _ = close(stdin.fd) }
        let streams: ([UInt8], [UInt8])
        switch Spawning.readBoth(child.stdout?.fd, child.stderr?.fd) {
        case .ok(let read): streams = read
        case .err(let error): return .err(error)
        }
        let output = (try Spawning.written(streams.0), try Spawning.written(streams.1))
        switch child.handle.wait() {
        case .err(let error): return .err(error)
        case .ok(let status): return .ok(ProcessOutput(status: status, stdout: output.0, stderr: output.1))
        }
    }
}

#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

extension Spawning {
    /// `waitpid` of the child, again where a signal interrupts it: its raw wait status.
    static func wait(_ pid: pid_t) -> RustResult<ProcessExitStatus, IoError> {
        var status: Int32 = 0
        while waitpid(pid, &status, 0) < 0 {
            if errno != EINTR { return .err(IoError(code: errno)) }
        }
        return .ok(ProcessExitStatus(raw: status))
    }

    /// `waitpid` of the child where it ended already: no status while it runs.
    static func tryWait(_ pid: pid_t) -> RustResult<ProcessExitStatus?, IoError> {
        var status: Int32 = 0
        switch FsCalls.checked(waitpid(pid, &status, WNOHANG)) {
        case .ok(let waited): return .ok(waited == 0 ? nil : ProcessExitStatus(raw: status))
        case .err(let error): return .err(error)
        }
    }

    /// Reads each pipe to its end at once, polling for whichever has something, as `read2`
    /// does, so that a child that fills one is never left waiting on it.
    static func readBoth(_ out: Int32?, _ err: Int32?) -> RustResult<([UInt8], [UInt8]), IoError> {
        var collected: [[UInt8]] = [[], []]
        var open: [(index: Swift.Int, descriptor: Int32)] = []
        if let out { open.append((0, out)) }
        if let err { open.append((1, err)) }
        defer { for (_, descriptor) in open { _ = close(descriptor) } }
        var buffer = [UInt8](repeating: 0, count: 64 * 1024)
        while !open.isEmpty {
            var polled = open.map { (_, descriptor) in pollfd(fd: descriptor, events: Int16(POLLIN), revents: 0) }
            if poll(&polled, nfds_t(polled.count), -1) < 0 {
                if errno == EINTR { continue }
                return .err(IoError(code: errno))
            }
            var finished: [Int32] = []
            for (slot, ready) in polled.enumerated() where ready.revents != 0 {
                let (index, descriptor) = open[slot]
                let count = buffer.withUnsafeMutableBytes { (bytes) in
                    read(descriptor, bytes.baseAddress, bytes.count)
                }
                if count < 0 {
                    if errno == EINTR { continue }
                    return .err(IoError(code: errno))
                }
                if count == 0 {
                    finished.append(descriptor)
                } else {
                    collected[index].append(contentsOf: buffer[..<count])
                }
            }
            for descriptor in finished { _ = close(descriptor) }
            open.removeAll { (_, descriptor) in finished.contains(descriptor) }
        }
        return .ok((collected[0], collected[1]))
    }

    /// What the child wrote to a pipe, in a vector grown as `read_to_end` grows it reading a pipe
    /// that holds all of it.
    static func written(_ bytes: [UInt8]) throws(Panic) -> Vec<UInt8> {
        let vector = OsStrs.new()
        var held = bytes[...]
        let place = MutRef(get: { held }, set: { value in held = value })
        // A read of bytes held in memory never fails.
        _ = try IoReads.defaultReadToEnd(SliceRead.self, place, vector, sizeHint: nil)
        return vector
    }
}

extension Process {
    /// `status`: every stream inherited unless told otherwise, and the wait status once standard
    /// input is closed; the other pipes close after.
    public static func commandStatus(_ command: MutRef<ProcessCommand>) throws(Panic)
        -> RustResult<ProcessExitStatus, IoError>
    {
        switch Spawning.spawn(command.value, fallback: .inherit, stdin: .inherit) {
        case .err(let error): return .err(error)
        case .ok(let child):
            if let stdin = child.stdin { _ = close(stdin) }
            let status = Spawning.wait(child.pid)
            for descriptor in [child.stdout, child.stderr] { if let descriptor { _ = close(descriptor) } }
            return status
        }
    }

    /// `output`: standard input empty and the others piped unless told otherwise, each read to
    /// its end before the child is waited for.
    public static func commandOutput(_ command: MutRef<ProcessCommand>) throws(Panic)
        -> RustResult<ProcessOutput, IoError>
    {
        switch Spawning.spawn(command.value, fallback: .piped, stdin: .null) {
        case .err(let error): return .err(error)
        case .ok(let child):
            if let stdin = child.stdin { _ = close(stdin) }
            let streams: ([UInt8], [UInt8])
            switch Spawning.readBoth(child.stdout, child.stderr) {
            case .ok(let read): streams = read
            case .err(let error): return .err(error)
            }
            switch Spawning.wait(child.pid) {
            case .err(let error): return .err(error)
            case .ok(let status):
                return .ok(ProcessOutput(status: status, stdout: try Spawning.written(streams.0), stderr: try Spawning.written(streams.1)))
            }
        }
    }
}

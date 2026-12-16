#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif
#if canImport(ObjectiveC)
    import ObjectiveC
#endif
import RydshiftSystem
import Synchronization

/// How a program's `main`, and a function the conformance runner calls as one, end the process.
public enum Process {
    /// The exit status of a process whose main thread panicked.
    static let panicStatus: Int32 = 101

    /// The identity of the process running the program.
    public static func id() -> UInt32 {
        UInt32(bitPattern: getpid())
    }

    /// A binary's `fn main()`: a panic is reported on standard error and ends the process with
    /// status 101, as in Rust.
    public static func run(_ main: () throws(Panic) -> Void) -> Never {
        runReporting(main, reportUnit)
    }

    /// A binary's `main` that returns a value `report` gives the process status for.
    public static func runReporting<Value>(
        _ main: () throws(Panic) -> Value,
        _ report: (Value) throws(Panic) -> Int32
    ) -> Never {
        started()
        Panics.reportPanics()
        var status: Int32 = 0
        do {
            try drained { () throws(Panic) in
                status = try report(main())
            }
        } catch let panic {
            // One no hook saw began where no Rust frame was, and is reported where it ends.
            if !panic.reported, panic.location != nil { PanicHook.run(panic) }
            Panics.dispose(panic)
            Io.exit(panicStatus)
        }
        Io.exit(status)
    }

    /// What Rust's runtime does before `main`: a write to a pipe no one reads fails with
    /// `BrokenPipe` rather than ending the process, as `SIGPIPE` is ignored. Rust aborts where
    /// that cannot be set.
    static func started() {
        if rydshift_ignore_sigpipe() == -1 {
            Io.writeStderr(Array("fatal runtime error: assertion failed: signal(libc::SIGPIPE, handler) != libc::SIG_ERR\n".utf8))
            abort()
        }
    }

    /// The status `()` ends the process with.
    public static func reportUnit(_ value: Void) -> Int32 {
        0
    }

    /// The status an `ExitCode` ends the process with.
    public static func reportExitCode(_ value: ExitCode) -> Int32 {
        Int32(value.code)
    }

    /// The status a `Result` ends the process with, reporting an error with its `Debug`.
    public static func reportResult<Held, Failure, Shown: DebugWitness>(
        _ report: @escaping (Held) throws(Panic) -> Int32,
        _ shown: Shown.Type
    ) -> (RustResult<Held, Failure>) throws(Panic) -> Int32 where Shown.Value == Failure {
        { (result: RustResult<Held, Failure>) throws(Panic) in
            switch result {
            case .ok(let held):
                return try report(held)
            case .err(let failure):
                Io.writeStderr(Array("Error: ".utf8) + (try Formatter.debugged(failure, shown)) + [0x0A])
                return 1
            }
        }
    }

    /// Where the entry the conformance runner runs writes the message of a panic that ends it.
    nonisolated(unsafe) static var entryPanicFile: Swift.String?

    /// The location the default hook last saw a panic report, on any thread, in an entry the
    /// conformance runner runs: what its native probe records through the hook it installs in
    /// the default's place, which a program's own `set_hook` replaces.
    static let entryHookLocation = Synchronization.Mutex<Location?>(nil)

    /// Runs `entry` as the conformance runner calls a fixture's entry: the message of a panic
    /// that ends it goes to `panicFile`, so it is read exactly and never mistaken for the
    /// program's own standard error.
    public static func runEntry(_ entry: () throws(Panic) -> Void, panicFile: Swift.String) -> Never {
        started()
        entryPanicFile = panicFile
        do {
            try drained(entry)
        } catch let panic {
            endWith(panic)
        }
        Io.exit(0)
    }

    /// `body`, in an autorelease pool where the platform has them: what the platform kept for the
    /// moment while it ran is let go of once it ends, as an app's run loop lets go of it after
    /// each event, so a Rust value only that kept is dropped before the process ends.
    static func drained(_ body: () throws(Panic) -> Void) throws(Panic) {
        let ended = pooled { () -> Panic? in
            do throws(Panic) {
                try body()
            } catch let panic {
                return panic
            }
            return nil
        }
        if let ended {
            throw ended
        }
    }

    /// `body` in an autorelease pool where the platform has them, and as it is elsewhere.
    private static func pooled<Result>(_ body: () -> Result) -> Result {
        #if canImport(ObjectiveC)
            autoreleasepool(invoking: body)
        #else
            body()
        #endif
    }

    /// Ends the process with `panic` as a panic that leaves `main` ends it: one out of code the
    /// platform calls, which no Rust frame is under to unwind into.
    public static func endWith(_ panic: Panic) -> Never {
        guard let panicFile = entryPanicFile else {
            // A panic is reported once: by the hook of a binary as it began, and otherwise here.
            if (!panic.reported || !Panics.reporting), let location = panic.location {
                Io.writeStderr(Panics.report(
                    panic, at: location, PanicHook.threadName, PanicHook.threadId))
            }
            Panics.dispose(panic)
            Io.exit(panicStatus)
        }
        Io.flushStdout()
        let report = entryHookLocation.withLock { (location: inout Location?) -> [UInt8] in
            location.map { (seen: Location) in Panics.locationText(seen) + [0x0A] } ?? []
        } + panic.message
        if !write(report, to: panicFile) {
            Io.writeStderr(Array("panicked: ".utf8) + panic.message + [0x0A])
            Io.writeStderr(Array("cannot write the panic file \(panicFile)\n".utf8))
            Io.exit(1)
        }
        Panics.dispose(panic)
        Io.exit(panicStatus)
    }

    /// Writes `bytes` to the file at `path`, replacing it; false when it cannot.
    static func write(_ bytes: [UInt8], to path: Swift.String) -> Bool {
        guard let file = fopen(path, "wb") else { return false }
        let written = bytes.withUnsafeBufferPointer { buffer in
            fwrite(buffer.baseAddress, 1, buffer.count, file)
        }
        return fclose(file) == 0 && written == bytes.count
    }
}

#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// How a program's `main`, and a function the conformance runner calls as one, end the process.
public enum Process {
    /// The exit status of a process whose main thread panicked.
    static let panicStatus: Int32 = 101

    /// A binary's `fn main()`: a panic is reported on standard error and ends the process with
    /// status 101, as in Rust.
    public static func run(_ main: () throws(Panic) -> Void) -> Never {
        Panics.reportPanics()
        do {
            try main()
        } catch let panic {
            Io.writeStderr(Panics.report(panic.message))
            Io.exit(panicStatus)
        }
        Io.exit(0)
    }

    /// Where the entry the conformance runner runs writes the message of a panic that ends it.
    nonisolated(unsafe) static var entryPanicFile: Swift.String?

    /// Runs `entry` as the conformance runner calls a fixture's entry: the message of a panic
    /// that ends it goes to `panicFile`, so it is read exactly and never mistaken for the
    /// program's own standard error.
    public static func runEntry(_ entry: () throws(Panic) -> Void, panicFile: Swift.String) -> Never {
        entryPanicFile = panicFile
        do {
            try entry()
        } catch let panic {
            endWith(panic)
        }
        Io.exit(0)
    }

    /// Ends the process with `panic` as a panic that leaves `main` ends it: one out of code the
    /// platform calls, which no Rust frame is under to unwind into.
    public static func endWith(_ panic: Panic) -> Never {
        guard let panicFile = entryPanicFile else {
            Io.writeStderr(Panics.report(panic.message))
            Io.exit(panicStatus)
        }
        Io.flushStdout()
        if !write(panic.message, to: panicFile) {
            Io.writeStderr(Array("panicked: ".utf8) + panic.message + [0x0A])
            Io.writeStderr(Array("cannot write the panic file \(panicFile)\n".utf8))
            Io.exit(1)
        }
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

/// Calls into an island: Rust compiled natively for the program's own target and linked into
/// it, reached through the C functions its exports are. A panic in the island has unwound
/// inside it by the time an export returns, and is thrown here as the program's own.
public enum Island {
    /// Calls an export whose values cross as themselves, and gives what it gave back.
    public static func call<Answer>(_ entries: IslandEntries, _ export: () -> Answer) throws(Panic) -> Answer {
        try entered(entries)
        IslandCells.begin()
        let answer = calling(export)
        defer { IslandCells.settle() }
        try ended(entries, try outcome(entries))
        return answer
    }

    /// Runs `export`, an export of the island, as a call into it.
    static func calling<Answer>(_ export: () -> Answer) -> Answer {
        let state = ThreadState.current
        state.callingIsland += 1
        defer { state.callingIsland -= 1 }
        return export()
    }

    /// Runs `call`, the call of an island function that tracks its caller, which the program made
    /// at `at`: a panic the island locates at its own call of the function began there. An island
    /// that aborts reports the panic itself, so it is told where that is.
    public static func tracked<Answer>(
        _ entries: IslandEntries, _ at: Location, _ call: () throws(Panic) -> Answer
    ) throws(Panic) -> Answer {
        let state = ThreadState.current
        state.trackedSites.append(at)
        defer { state.trackedSites.removeLast() }
        if case .libraryCall = at.source {} else {
            let file = at.fileBytes
            if let start = entries.input(Swift.UInt(file.count)) {
                file.withUnsafeBufferPointer { (buffer: UnsafeBufferPointer<UInt8>) in
                    if let base = buffer.baseAddress { start.update(from: base, count: buffer.count) }
                }
                entries.callerSite(at.lineNumber, at.columnNumber)
            }
        }
        return try call()
    }

    /// What the arguments of a call that crosses as bytes are written into: text it lends is
    /// text of its own, as the function reads no address.
    public static func begin() -> IslandWriter {
        var writer = IslandWriter()
        writer.placesText = false
        return writer
    }

    /// What the arguments of a call of a function that reads addresses are written into: text it
    /// lends crosses with the storage it is in.
    public static func beginPlacing() -> IslandWriter {
        IslandWriter()
    }

    /// Calls an export with the bytes written into `writer` as its arguments, and gives the bytes
    /// of its answer to read.
    public static func send(
        _ entries: IslandEntries, _ writer: IslandWriter, _ export: () -> Void
    ) throws(Panic) -> IslandReader {
        // Routed before the arguments are handed: what waits on standard output crosses through
        // the same buffer.
        try entered(entries)
        IslandCells.begin()
        defer { IslandCells.settle() }
        return try asked(entries, writer, export)
    }

    /// A call that sends nothing home of the cells lent, as one of the support's, which runs no code
    /// of the program.
    static func asked(
        _ entries: IslandEntries, _ writer: IslandWriter, _ export: () -> Void
    ) throws(Panic) -> IslandReader {
        let state = ThreadState.current
        state.lentTexts.append(writer.lentTexts)
        defer { state.lentTexts.removeLast() }
        state.lentErrors.append(writer.lentErrors)
        defer { state.lentErrors.removeLast() }
        try hand(entries, writer)
        calling(export)
        try ended(entries, try outcome(entries))
        var reader = try answer(entries)
        if let lent = writer.lentValues { try reader.givenLentValues(lent, writer.lentLayouts) { IslandLinks.lent(entries.key.description, $0) } }
        return reader
    }

    /// A call whose function is lent places to change. The island writes them back before its
    /// answer, and `changed` reads them into the places that were lent, also when the call
    /// panicked: what the function changed before it panicked stays changed.
    public static func sendChanging(
        _ entries: IslandEntries, _ writer: IslandWriter, _ export: () -> Void,
        _ changed: (inout IslandReader) throws(Panic) -> Void
    ) throws(Panic) -> IslandReader {
        try entered(entries)
        IslandCells.begin()
        let state = ThreadState.current
        state.lentTexts.append(writer.lentTexts)
        defer { state.lentTexts.removeLast() }
        state.lentErrors.append(writer.lentErrors)
        defer { state.lentErrors.removeLast() }
        try hand(entries, writer)
        calling(export)
        defer { IslandCells.settle() }
        switch try outcome(entries) {
        case .returned:
            var reader = try answer(entries)
            if let lent = writer.lentValues { try reader.givenLentValues(lent, writer.lentLayouts) { IslandLinks.lent(entries.key.description, $0) } }
            try changed(&reader)
            return reader
        case .panicked:
            // Both are copied before `changed` runs, which may call into the island again.
            let panic = try message(entries)
            let location = try location(entries)
            var written = try answer(entries)
            try changed(&written)
            try Panics.raise(bytes: panic, at: location)
        case .program:
            let panic = programPanic(entries)
            var written = try answer(entries)
            try changed(&written)
            throw panic
        case .failed:
            try failed(entries)
        }
    }

    /// Drops a value the program held in the island, through the drop export of its type, as a
    /// direct call: a destructor that panics in the island panics here.
    public static func release(
        _ entries: IslandEntries, _ handle: IslandHandle, _ drop: @convention(c) (Swift.UInt) -> Void
    ) throws(Panic) {
        try call(entries) { drop(handle.address) }
    }

    /// Drops a value the program held in the island whose size only a pointer knows, through the
    /// drop export of its type, which takes the address and the pointer's metadata.
    public static func release(
        _ entries: IslandEntries, _ handle: IslandWideHandle,
        _ drop: @convention(c) (Swift.UInt, Swift.UInt) -> Void
    ) throws(Panic) {
        try call(entries) { drop(handle.address, handle.extent) }
    }

    /// A copy of the value of a `Copy` type `handle` holds, in a place of its own, through the
    /// copy export of its type. Rust copies such a value bit for bit, which runs no code that
    /// could panic.
    public static func copy(
        _ entries: IslandEntries, _ handle: IslandHandle,
        _ copy: @convention(c) (Swift.UInt) -> Swift.UInt
    ) -> IslandHandle {
        do {
            return IslandHandle(address: try call(entries) { copy(handle.address) })
        } catch {
            fatalError("rydshift: the island panicked copying a value of a `Copy` type, which runs no code")
        }
    }

    /// Writes the value of a `Copy` type `kept` holds as its handle, and has `writer` hold `kept`
    /// until the island has read it: the value that held `kept` may be gone before the call.
    public static func kept(_ kept: IslandKept, _ writer: inout IslandWriter) {
        writer.keep(kept)
        writer.number(kept.handle.address)
    }

    /// A copy of the value `kept` holds, which the call holds until the island has copied it:
    /// the value that held `kept` may be gone once its handle is read.
    public static func copy(
        _ entries: IslandEntries, _ kept: IslandKept,
        _ copy: @convention(c) (Swift.UInt) -> Swift.UInt
    ) -> IslandHandle {
        withExtendedLifetime(kept) { () -> IslandHandle in Island.copy(entries, kept.handle, copy) }
    }

    /// How the last call into the island ended.
    /// Readies a call into the island: the program's standard output goes through it from now
    /// on, and, where the program aborts on a panic, the island knows what the program calls this
    /// thread, which it reports a panic it ends the process with on.
    static func entered(_ entries: IslandEntries) throws(Panic) {
        try Io.route(entries)
        guard Panics.strategy == .abort else { return }
        let state = ThreadState.current
        let key = entries.key.description
        if state.namedIslands.contains(key) { return }
        // Its identifier's eight bytes, then its name.
        var identified = IslandWriter()
        identified.number(PanicHook.threadId)
        try hand(entries, IslandWriter(bytes: identified.bytes + PanicHook.threadName))
        entries.nameThread()
        try ended(entries, try outcome(entries))
        state.namedIslands.insert(key)
    }

    /// How the last call into the island ended. A panic the program raised while the island had
    /// it format an error goes on from here, as the island has returned.
    static func outcome(_ entries: IslandEntries) throws(Panic) -> IslandOutcome {
        let state = ThreadState.current
        if state.callingIsland == 0, let panic = state.hostPanic {
            state.hostPanic = nil
            throw panic
        }
        let number = entries.outcome()
        guard let outcome = IslandOutcome(number) else {
            fatalError("rydshift: the island reported an outcome it has no name for: \(number)")
        }
        return outcome
    }

    /// Throws the panic or the failure a call ended in.
    static func ended(_ entries: IslandEntries, _ outcome: IslandOutcome) throws(Panic) {
        switch outcome {
        case .returned:
            return
        case .panicked:
            try raised(entries)
        case .program:
            throw programPanic(entries)
        case .failed:
            try failed(entries)
        }
    }

    /// The program's panic the island unwound through in its last call, which the program kept.
    static func programPanic(_ entries: IslandEntries) -> Panic {
        IslandProxies.shared.taken(entries.programPanic())
    }

    /// Throws the panic that ended the island's last call, where the island reports it began.
    static func raised(_ entries: IslandEntries) throws(Panic) -> Never {
        try Panics.raise(bytes: try message(entries), at: try location(entries))
    }

    /// What the island answered breaks what it promises, which generated code finds as it reads
    /// the answer: the process ends, as no Rust program asks it of an island.
    public static func broken(_ message: StaticString) -> Never {
        fatalError("rydshift: \(message)")
    }

    /// The island could not do what the call needed of it, which no Rust program asks of it: a
    /// defect of the runtime or of the island's build. Its message says what.
    static func failed(_ entries: IslandEntries) throws(Panic) -> Never {
        let text = Swift.String(decoding: try message(entries), as: UTF8.self)
        fatalError("rydshift: the island could not do what a call needs of it: \(text)")
    }

    /// Where the panic that ended the island's last call began, as the island reports it. It gives
    /// none for one located at its call of a `#[track_caller]` function, which began where the
    /// program called that function.
    static func location(_ entries: IslandEntries) throws(Panic) -> Location {
        if entries.locationFile() == nil, let site = ThreadState.current.trackedSites.last {
            return site
        }
        let file = try copied(entries.locationFile(), entries.locationFileLength(), "a file")
        return Location(received: file, line: entries.locationLine(), column: entries.locationColumn())
    }

    /// The message the island left of its last call, which it keeps until the next one.
    static func message(_ entries: IslandEntries) throws(Panic) -> [UInt8] {
        try copied(entries.message(), entries.messageLength(), "a message")
    }

    /// The bytes the island answered its last call with, which it keeps until the next one.
    static func answer(_ entries: IslandEntries) throws(Panic) -> IslandReader {
        IslandReader(bytes: try copied(entries.output(), entries.outputLength(), "an answer"))
    }

    /// The `length` bytes at `start` in the island's memory.
    static func copied(
        _ start: UnsafePointer<UInt8>?, _ length: Swift.UInt, _ what: Swift.String
    ) throws(Panic) -> [UInt8] {
        if length == 0 { return [] }
        guard let start, let count = Swift.Int(exactly: length) else {
            fatalError("rydshift: the island gave no place for \(what) of \(length) bytes")
        }
        return Array(UnsafeBufferPointer(start: start, count: count))
    }

    /// Writes the bytes of a call's arguments where the island makes room for them.
    static func hand(_ entries: IslandEntries, _ writer: IslandWriter) throws(Panic) {
        guard let start = entries.input(Swift.UInt(writer.bytes.count)) else {
            fatalError("rydshift: the island has no room for the \(writer.bytes.count) bytes of a call's arguments")
        }
        writer.bytes.withUnsafeBufferPointer { (buffer: UnsafeBufferPointer<UInt8>) in
            if let base = buffer.baseAddress {
                start.update(from: base, count: buffer.count)
            }
        }
    }
}

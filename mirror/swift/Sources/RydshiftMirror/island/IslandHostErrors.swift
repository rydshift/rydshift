/// The errors of the program a native island holds: the payload of an `io::Error` it was handed
/// or lent, and the source of one, each by a handle into one table of the process. The island
/// formats one, asks for its source and lets go of it through the C functions here, which it
/// links by their names (`rydshift_island/src/wire/error.rs`), saying as it lets go whether it
/// owned it. A panic of the program's while it formats is kept for the call into the island it
/// happened under, which throws it once the island returns: Rust code is on the stack.
final class IslandHostErrors: @unchecked Sendable {
    // Shared across threads safely: every field is read and written under `monitor`.
    static let shared = IslandHostErrors()

    let monitor = Monitor()
    var lent: [UInt64: DynError] = [:]
    /// Handles start at 1: 0 is none.
    var next: UInt64 = 1

    /// Hands `error` to the island, and gives its handle.
    func lend(_ error: DynError) -> UInt64 {
        monitor.locked { () -> UInt64 in
            let handle = next
            next += 1
            lent[handle] = error
            return handle
        }
    }

    /// The error at `handle`, which the island holds.
    func held(_ handle: UInt64) -> DynError {
        let error = monitor.locked { () -> DynError? in lent[handle] }
        guard let error else {
            fatalError("rydshift: the island holds no error of the program's by the handle \(handle)")
        }
        return error
    }

    /// The error the island gives back by its handle, which it holds no longer.
    func takeBack(_ handle: UInt64) -> DynError {
        let error = monitor.locked { () -> DynError? in lent.removeValue(forKey: handle) }
        guard let error else {
            fatalError("rydshift: the island gave back an error of the program's by a handle it does not hold (\(handle))")
        }
        return error
    }

    /// Keeps `panic`, which the program raised while the island had it format an error, for the
    /// call into the island it happened under. A thread the island spawned has no such call, so
    /// the program aborts, saying why.
    static func panicked(_ panic: Panic) {
        let state = ThreadState.current
        guard state.callingIsland > 0 else {
            fatalError("rydshift: a thread the island spawned panicked formatting an error of the program's, which has no caller to unwind to here")
        }
        if state.hostPanic == nil { state.hostPanic = panic }
    }

    /// A formatter into `sink` of the options of a formatter of the island's, as it writes them:
    /// as the program writes its own.
    static func formatter(_ reader: inout IslandReader, into sink: ByteSink) throws(Panic) -> Formatter {
        let formatter = Formatter(sink)
        formatter.fill = try IslandCodecs.char.decode(&reader)
        switch try reader.number(UInt8.self) {
        case 0: formatter.align = nil
        case 1: formatter.align = .left
        case 2: formatter.align = .right
        case 3: formatter.align = .center
        case let byte: fatalError("rydshift: the island named no alignment by \(byte)")
        }
        switch try reader.number(UInt8.self) {
        case 0: break
        case 1: formatter.signPlus = true
        case 2: formatter.signMinus = true
        case let byte: fatalError("rydshift: the island named no sign by \(byte)")
        }
        formatter.alternate = try IslandCodecs.bool.decode(&reader)
        formatter.zeroPad = try IslandCodecs.bool.decode(&reader)
        formatter.width = try IslandCodecs.option(IslandCodecs.u16).decode(&reader).map { value in Swift.Int(value) }
        formatter.precision = try IslandCodecs.option(IslandCodecs.u16).decode(&reader).map { value in Swift.Int(value) }
        switch try reader.number(UInt8.self) {
        case 0: formatter.debugHex = nil
        case 1: formatter.debugHex = .lower
        case 2: formatter.debugHex = .upper
        case let byte: fatalError("rydshift: the island named no way of writing integers by \(byte)")
        }
        try reader.finish()
        return formatter
    }
}

/// Formats the error at `handle` by the island's options, keeps the text for `rydshift_error_text`,
/// and gives its length, or -1 where formatting failed.
@_cdecl("rydshift_error_format")
public func rydshiftErrorFormat(
    _ handle: UInt64, _ debug: UInt32, _ spec: UnsafePointer<UInt8>?, _ length: Swift.UInt
) -> Int64 {
    do throws(Panic) {
        var reader = IslandReader(bytes: try Island.copied(spec, length, "a formatter's options"))
        let sink = ByteSink()
        let formatter = try IslandHostErrors.formatter(&reader, into: sink)
        let error = IslandHostErrors.shared.held(handle)
        let result = debug == 1 ? try error.debug(formatter) : try error.display(formatter)
        guard case .ok = result else { return -1 }
        ThreadState.current.errorText = sink.bytes
        return Int64(sink.bytes.count)
    } catch {
        IslandHostErrors.panicked(error)
        return -1
    }
}

/// Writes the text of the last error formatted on this thread at `into`, where the island made
/// room for it.
@_cdecl("rydshift_error_text")
public func rydshiftErrorText(_ into: UnsafeMutablePointer<UInt8>?) {
    let state = ThreadState.current
    let text = state.errorText
    state.errorText = []
    guard let into else { return }
    text.withUnsafeBufferPointer { (buffer: UnsafeBufferPointer<UInt8>) in
        if let base = buffer.baseAddress { into.update(from: base, count: buffer.count) }
    }
}

/// The handle of the source of the error at `handle`, which it lends, or 0 for none.
@_cdecl("rydshift_error_source")
public func rydshiftErrorSource(_ handle: UInt64) -> UInt64 {
    do throws(Panic) {
        guard let source = try IslandHostErrors.shared.held(handle).source() else { return 0 }
        return IslandHostErrors.shared.lend(source)
    } catch {
        IslandHostErrors.panicked(error)
        return 0
    }
}

/// The deprecated description of the error at `handle`, kept for `rydshift_error_text` as a
/// formatting's text is, and its length, or -1 where it panicked.
@_cdecl("rydshift_error_description")
public func rydshiftErrorDescription(_ handle: UInt64) -> Int64 {
    do throws(Panic) {
        let description = try IslandHostErrors.shared.held(handle).description()
        ThreadState.current.errorText = Array(description.bytes)
        return Int64(description.bytes.count)
    } catch {
        IslandHostErrors.panicked(error)
        return -1
    }
}

/// The handle of the deprecated cause of the error at `handle`, which it lends, or 0 for none.
@_cdecl("rydshift_error_cause")
public func rydshiftErrorCause(_ handle: UInt64) -> UInt64 {
    do throws(Panic) {
        guard let cause = try IslandHostErrors.shared.held(handle).cause() else { return 0 }
        return IslandHostErrors.shared.lend(cause)
    } catch {
        IslandHostErrors.panicked(error)
        return 0
    }
}

/// Lets go of the error at `handle`, which drops where the island owned it.
@_cdecl("rydshift_error_release")
public func rydshiftErrorRelease(_ handle: UInt64, _ owned: UInt32) {
    let error = IslandHostErrors.shared.takeBack(handle)
    guard owned == 1 else { return }
    do throws(Panic) {
        try error.drop()
    } catch {
        IslandHostErrors.panicked(error)
    }
}

extension IslandWriter {
    /// Lends `error` to the island for the call this writes, which its answer may refer to, and
    /// writes its handle.
    mutating func lent(_ error: DynError) {
        // Handed over, it is lent no further: the island's copy of the cell it is in keeps the
        // handle it has.
        if handing { return number(UInt64(0)) }
        let handle = IslandHostErrors.shared.lend(error)
        lentErrors[handle] = error
        number(handle)
    }
}

/// The iterators of `std::env`: the arguments and the variables, as operating-system text and as
/// strings, which `unwrap` each as Rust's do, and the paths a list holds, split as `slice::Split`
/// splits it.

/// `into_string().unwrap()` of `bytes`, which panics at `location` where they are not UTF-8.
func unwrappedString(_ bytes: Vec<UInt8>, at location: Location) throws(Panic) -> RustString {
    switch OsStrs.intoString(bytes) {
    case .ok(let text): return text
    case .err(let held):
        let shown = ByteSink()
        _ = try PathText.debug(held.elements[...], Formatter(shown))
        var message = Swift.Array("called `Result::unwrap()` on an `Err` value: ".utf8)
        message.append(contentsOf: shown.bytes)
        try Panics.raise(displayed: Str(bytes: message[...]), at: location)
    }
}

/// `env::ArgsOs`: what is left of the arguments, in a vector's iterator.
public final class EnvArgsOs: Iter<Vec<UInt8>> {
    var remaining: [Vec<UInt8>]

    init(_ remaining: [Vec<UInt8>]) {
        self.remaining = remaining
    }

    override func nextImpl() throws(Panic) -> Vec<UInt8>? {
        remaining.isEmpty ? nil : remaining.removeFirst()
    }

    override func nextBackImpl() throws(Panic) -> Vec<UInt8>? {
        remaining.popLast()
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        (Swift.UInt(remaining.count), Swift.UInt(remaining.count))
    }
}

/// `env::Args`: the arguments as strings, each `unwrap`ped.
public final class EnvArgs: Iter<RustString> {
    let inner: EnvArgsOs

    init(_ inner: EnvArgsOs) {
        self.inner = inner
    }

    override func nextImpl() throws(Panic) -> RustString? {
        guard let next = try inner.next() else { return nil }
        return try unwrappedString(next, at: StdLocations.current.library.envArgsNext)
    }

    override func nextBackImpl() throws(Panic) -> RustString? {
        guard let last = try inner.nextBack() else { return nil }
        return try unwrappedString(last, at: StdLocations.current.library.envArgsNextBack)
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { try inner.sizeHint() }
}

/// `env::VarsOs`: what is left of the variables as they were when it was made.
public final class EnvVarsOs: Iter<(Vec<UInt8>, Vec<UInt8>)> {
    var remaining: [(Vec<UInt8>, Vec<UInt8>)]

    init(_ remaining: [(Vec<UInt8>, Vec<UInt8>)]) {
        self.remaining = remaining
    }

    override func nextImpl() throws(Panic) -> (Vec<UInt8>, Vec<UInt8>)? {
        remaining.isEmpty ? nil : remaining.removeFirst()
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        (Swift.UInt(remaining.count), Swift.UInt(remaining.count))
    }
}

/// `env::Vars`: the variables as strings, the name `unwrap`ped before the value.
public final class EnvVars: Iter<(RustString, RustString)> {
    let inner: EnvVarsOs

    init(_ inner: EnvVarsOs) {
        self.inner = inner
    }

    override func nextImpl() throws(Panic) -> (RustString, RustString)? {
        guard let (key, value) = try inner.next() else { return nil }
        let library = StdLocations.current.library
        let name = try unwrappedString(key, at: library.envVarsKey)
        return (name, try unwrappedString(value, at: library.envVarsValue))
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { try inner.sizeHint() }
}

/// `env::SplitPaths`: what is left of the list, or nothing once its last path is given.
public final class SplitPaths: Iter<Vec<UInt8>> {
    var remaining: ArraySlice<UInt8>?

    init(_ remaining: ArraySlice<UInt8>) {
        self.remaining = remaining
    }

    override func nextImpl() throws(Panic) -> Vec<UInt8>? {
        guard let held = remaining else { return nil }
        guard let end = held.firstIndex(of: Env.separator) else {
            remaining = nil
            return OsStrs.made(Swift.Array(held))
        }
        remaining = held[(end + 1)...]
        return OsStrs.made(Swift.Array(held[..<end]))
    }

    /// `slice::Split`'s: one more than the bytes left at most, and at least one, until it ends.
    override func sizeHintImpl() throws(Panic) -> SizeHint {
        guard let held = remaining else { return (0, 0) }
        return (1, Swift.UInt(held.count) + 1)
    }
}

// The methods of `Option<T>`, which Swift holds as `T?`. `map` is Swift's own, which Rust's is.

extension Optional {
    public func unwrap(at location: Location) throws(Panic) -> Wrapped {
        guard let payload = self else { try Panics.raise("called `Option::unwrap()` on a `None` value", at: location) }
        return payload
    }

    public func expect(_ message: Str, at location: Location) throws(Panic) -> Wrapped {
        guard let payload = self else { try Panics.raise(displayed: message, at: location) }
        return payload
    }

    public var isSome: Swift.Bool { self != nil }

    public var isNone: Swift.Bool { self == nil }

    public func isSomeAnd(_ predicate: (Wrapped) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        guard let payload = self else { return false }
        return try predicate(payload)
    }

    public func isNoneOr(_ predicate: (Wrapped) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        guard let payload = self else { return true }
        return try predicate(payload)
    }

    public func andThen<Mapped>(_ operation: (Wrapped) throws(Panic) -> Mapped?) throws(Panic) -> Mapped? {
        guard let payload = self else { return nil }
        return try operation(payload)
    }

    /// `Option::unwrap_unchecked`: the value, which the caller has made sure of, so where it
    /// is called reports nothing.
    public func unwrapUnchecked(at location: Location) -> Wrapped {
        guard let payload = self else {
            fatalError("rydshift: Option::unwrap_unchecked called on None")
        }
        return payload
    }

    /// `Option::inspect`: the option, after `operation` has seen its value.
    public func inspect(_ operation: (Wrapped) throws(Panic) -> Void) throws(Panic) -> Wrapped? {
        if let held = self { try operation(held) }
        return self
    }

    /// `Option::and`: `other` where this holds a value, and none otherwise.
    public func and<Other>(_ other: Other?) -> Other? {
        self == nil ? nil : other
    }

    public func or(_ other: Wrapped?) -> Wrapped? {
        self ?? other
    }

    public func orElse(_ operation: () throws(Panic) -> Wrapped?) throws(Panic) -> Wrapped? {
        guard let payload = self else { return try operation() }
        return payload
    }

    public func xor(_ other: Wrapped?) -> Wrapped? {
        switch (self, other) {
        case (let payload?, nil), (nil, let payload?): return payload
        case (_?, _?), (nil, nil): return nil
        }
    }

    public func filter(_ predicate: (Wrapped) throws(Panic) -> Swift.Bool) throws(Panic) -> Wrapped? {
        guard let payload = self, try predicate(payload) else { return nil }
        return payload
    }

    public func unwrapOr(_ fallback: Wrapped) -> Wrapped {
        self ?? fallback
    }

    public func unwrapOrElse(_ operation: () throws(Panic) -> Wrapped) throws(Panic) -> Wrapped {
        guard let payload = self else { return try operation() }
        return payload
    }

    public func unwrapOrDefault<Defaulted: DefaultWitness>(_ defaulted: Defaulted.Type) throws(Panic) -> Wrapped
    where Defaulted.Value == Wrapped {
        guard let payload = self else { return try Defaulted.default() }
        return payload
    }

    public func mapOr<Mapped>(_ fallback: Mapped, _ operation: (Wrapped) throws(Panic) -> Mapped) throws(Panic)
        -> Mapped
    {
        guard let payload = self else { return fallback }
        return try operation(payload)
    }

    public func mapOrElse<Mapped>(
        _ fallback: () throws(Panic) -> Mapped, _ operation: (Wrapped) throws(Panic) -> Mapped
    ) throws(Panic) -> Mapped {
        guard let payload = self else { return try fallback() }
        return try operation(payload)
    }

    public func okOr<Failure>(_ error: Failure) -> RustResult<Wrapped, Failure> {
        guard let payload = self else { return .err(error) }
        return .ok(payload)
    }

    public func okOrElse<Failure>(_ error: () throws(Panic) -> Failure) throws(Panic) -> RustResult<Wrapped, Failure> {
        guard let payload = self else { return .err(try error()) }
        return .ok(payload)
    }

    public func zip<Other>(_ other: Other?) -> (Wrapped, Other)? {
        guard let payload = self, let paired = other else { return nil }
        return (payload, paired)
    }

    public func flatten<Inner>() -> Inner? where Wrapped == Inner? {
        self ?? nil
    }

    /// `Option::transpose`: `Some(Ok(x))` is `Ok(Some(x))`, `Some(Err(e))` is `Err(e)`, and
    /// `None` is `Ok(None)`.
    public func transpose<Held, Failure>() -> RustResult<Held?, Failure> where Wrapped == RustResult<Held, Failure> {
        switch self {
        case .ok(let held)?: .ok(held)
        case .err(let failure)?: .err(failure)
        case nil: .ok(nil)
        }
    }

    public func unzip<Left, Right>() -> (Left?, Right?) where Wrapped == (Left, Right) {
        guard let (left, right) = self else { return (nil, nil) }
        return (left, right)
    }

    /// `cloned` of an `Option<&T>`, by `Cloning`.
    public func cloned<Cloning: CloneWitness>(_ cloning: Cloning.Type) throws(Panic) -> Wrapped?
    where Cloning.Value == Wrapped {
        guard let payload = self else { return nil }
        return try Cloning.clone(payload, at: StdLocations.current.library.optionClonedValue)
    }
}

/// The methods of an `Option` that change it in place, through a `&mut` of it.
extension MutRef {
    public func take<Payload>() -> Payload? where Element == Payload? {
        let taken = value
        value = nil
        return taken
    }

    public func takeIf<Payload>(_ predicate: (MutRef<Payload>) throws(Panic) -> Swift.Bool) throws(Panic)
        -> Payload? where Element == Payload?
    {
        guard value != nil, try predicate(payload()) else { return nil }
        return take()
    }

    public func replace<Payload>(_ replacement: Payload) -> Payload? where Element == Payload? {
        let taken = value
        value = replacement
        return taken
    }

    /// The place of the payload, which `insert` and `get_or_insert_with` lend.
    public func payload<Payload>() -> MutRef<Payload> where Element == Payload? {
        MutRef<Payload>(
            get: {
                guard let payload = self.value else { fatalError("the payload of a `None` borrowed") }
                return payload
            },
            set: { written in self.value = written })
    }

    public func insert<Payload>(_ inserted: Payload) -> MutRef<Payload> where Element == Payload? {
        value = inserted
        return payload()
    }

    /// `insert` where the payload has glue: the old payload is gone before it is dropped, and
    /// the already-made replacement is written even when that drop panics.
    public func insert<Payload>(
        _ inserted: Payload, _ dropPayload: @escaping (Payload) throws(Panic) -> Void
    ) throws(Panic) -> MutRef<Payload> where Element == Payload? {
        let previous = value
        value = nil
        do {
            if let previous { try dropPayload(previous) }
        } catch let panic {
            value = inserted
            throw panic
        }
        value = inserted
        return payload()
    }

    public func getOrInsert<Payload>(_ inserted: Payload) -> MutRef<Payload> where Element == Payload? {
        if value == nil { value = inserted }
        return payload()
    }

    /// `get_or_insert` where the payload has glue: an unused value is dropped before the place
    /// of the existing payload is returned.
    public func getOrInsert<Payload>(
        _ inserted: Payload, _ dropInserted: @escaping (Payload) throws(Panic) -> Void
    ) throws(Panic) -> MutRef<Payload> where Element == Payload? {
        if value == nil {
            value = inserted
        } else {
            try dropInserted(inserted)
        }
        return payload()
    }

    public func getOrInsertWith<Payload>(_ operation: () throws(Panic) -> Payload) throws(Panic) -> MutRef<Payload>
    where Element == Payload? {
        if value == nil { value = try operation() }
        return payload()
    }

    /// `get_or_insert_default`: the payload, the default of its type inserted where there is none.
    public func getOrInsertDefault<Payload, Made: DefaultWitness>(_ witness: Made.Type) throws(Panic)
        -> MutRef<Payload> where Element == Payload?, Made.Value == Payload
    {
        if value == nil { value = try Made.default() }
        return payload()
    }

    /// `as_mut`: the place of the payload, where there is one.
    public func asMut<Payload>() -> MutRef<Payload>? where Element == Payload? {
        value == nil ? nil : payload()
    }

    /// Maps the place of a present payload, preserving writes into this option.
    public func mapPayload<Payload, Lent>(
        _ operation: (MutRef<Payload>) throws(Panic) -> Lent
    ) throws(Panic) -> Lent? where Element == Payload? {
        guard value != nil else { return nil }
        return try operation(payload())
    }
}

extension Swift.Bool {
    /// `bool::then`: the closure's value where it is true, and nothing run where it is not.
    public func then<Value>(_ operation: () throws(Panic) -> Value) throws(Panic) -> Value? {
        self ? try operation() : nil
    }

    /// `bool::then_some`.
    public func thenSome<Value>(_ value: Value) -> Value? {
        self ? value : nil
    }
}

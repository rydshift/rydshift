// `FromIterator`, `Sum` and `Product` of the standard library's types.

extension Iter {
    /// `Vec`'s `FromIterator`.
    public func collectVec() throws(Panic) -> Vec<Item> {
        let vector = Vec<Item>()
        while let value = try next() { vector.push(value) }
        return vector
    }

    /// `()`'s `FromIterator`: every item taken.
    public func collectUnit() throws(Panic) {
        while try next() != nil {}
    }

    /// What `Option<C>`'s `FromIterator` gathers: the payloads until an item is `None`, after
    /// which none is taken.
    func gatheredSome<Payload>(_ gather: (Payload) -> Void) throws(Panic) -> Swift.Bool
    where Item == Payload? {
        while let value = try next() {
            guard let payload = value else { return false }
            gather(payload)
        }
        return true
    }

    /// What `Result<C, E>`'s `FromIterator` gathers: the payloads until an item is an `Err`,
    /// which it gives.
    func gatheredOk<Payload, Failure>(_ gather: (Payload) -> Void) throws(Panic) -> Failure?
    where Item == RustResult<Payload, Failure> {
        while let value = try next() {
            switch value {
            case .ok(let payload): gather(payload)
            case .err(let failure): return failure
            }
        }
        return nil
    }

    public func collectOptionVec<Payload>() throws(Panic) -> Vec<Payload>? where Item == Payload? {
        let vector = Vec<Payload>()
        return try gatheredSome { (payload: Payload) in vector.push(payload) } ? vector : nil
    }

    public func collectResultVec<Payload, Failure>() throws(Panic) -> RustResult<Vec<Payload>, Failure>
    where Item == RustResult<Payload, Failure> {
        let vector = Vec<Payload>()
        if let failure = try gatheredOk({ (payload: Payload) in vector.push(payload) }) { return .err(failure) }
        return .ok(vector)
    }

    public func collectOptionUnit() throws(Panic) -> Void? where Item == Void? {
        try gatheredSome { (_: Void) in } ? () : nil
    }

    public func collectResultUnit<Failure>() throws(Panic) -> RustResult<Void, Failure>
    where Item == RustResult<Void, Failure> {
        if let failure = try gatheredOk({ (_: Void) in }) { return .err(failure) }
        return .ok(())
    }
}

/// What text is made of, as `String`'s `FromIterator` takes it: a `char`, a `&str` or a
/// `String`.
public protocol TextPart {
    func written(to text: RustString)
}

extension Unicode.Scalar: TextPart {
    public func written(to text: RustString) {
        text.push(self)
    }
}

extension Str: TextPart {
    public func written(to text: RustString) {
        text.pushStr(self)
    }
}

extension RustString: TextPart {
    public func written(to text: RustString) {
        text.pushStr(str)
    }
}

extension Iter where Item: TextPart {
    /// `String`'s `FromIterator`.
    public func collectString() throws(Panic) -> RustString {
        let text = RustString()
        while let part = try next() { part.written(to: text) }
        return text
    }
}

extension Iter {
    public func collectOptionString<Part: TextPart>() throws(Panic) -> RustString? where Item == Part? {
        let text = RustString()
        return try gatheredSome { (part: Part) in part.written(to: text) } ? text : nil
    }

    public func collectResultString<Part: TextPart, Failure>() throws(Panic) -> RustResult<RustString, Failure>
    where Item == RustResult<Part, Failure> {
        let text = RustString()
        if let failure = try gatheredOk({ (part: Part) in part.written(to: text) }) { return .err(failure) }
        return .ok(text)
    }

    /// `Sum` and `Product` of `Option<T>`: the fold until an item is `None`, which it is.
    public func foldSome<Payload>(_ initial: Payload, _ combine: (Payload, Payload) throws(Panic) -> Payload)
        throws(Panic) -> Payload? where Item == Payload?
    {
        var total = initial
        while let value = try next() {
            guard let payload = value else { return nil }
            total = try combine(total, payload)
        }
        return total
    }

    /// `Sum` and `Product` of `Result<T, E>`: the fold until an item is an `Err`, which it is.
    public func foldOk<Payload, Failure>(
        _ initial: Payload, _ combine: (Payload, Payload) throws(Panic) -> Payload
    ) throws(Panic) -> RustResult<Payload, Failure> where Item == RustResult<Payload, Failure> {
        var total = initial
        while let value = try next() {
            switch value {
            case .ok(let payload): total = try combine(total, payload)
            case .err(let failure): return .err(failure)
            }
        }
        return .ok(total)
    }
}

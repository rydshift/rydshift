// `FromIterator`, and the `Sum` and `Product` of options and results, as Rust's step what they
// gather.

/// Rust's `GenericShunt`: the payloads of an iterator of options or results, until one is a
/// `None` or an `Err`, which it keeps. Each item is taken by a `try_fold` of the source.
final class Shunt<Source, Payload, Residual>: Iter<Payload> {
    let source: Iter<Source>
    let branch: (Source) -> Flow<Payload, Residual>
    var residual: Residual?

    init(_ source: Iter<Source>, _ branch: @escaping (Source) -> Flow<Payload, Residual>) {
        self.source = source
        self.branch = branch
    }

    override func next() throws(Panic) -> Payload? {
        stopped(try tryFold(()) { (_: Void, payload: Payload) throws(Panic) -> Flow<Void, Payload> in .stop(payload) })
    }

    override func sizeHint() throws(Panic) -> SizeHint {
        residual == nil ? (0, try source.sizeHint().1) : (0, 0)
    }

    override func tryFold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Payload) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        let flow: Flow<Accumulated, Flow<Accumulated, Stop>> = try source.tryFold(initial) {
            (accumulated: Accumulated, item: Source) throws(Panic) in
            switch branch(item) {
            case .proceed(let payload):
                switch try folder(accumulated, payload) {
                case .proceed(let folded): return .proceed(folded)
                case .stop(let stop): return .stop(.stop(stop))
                }
            case .stop(let stop):
                residual = stop
                return .stop(.proceed(accumulated))
            }
        }
        switch flow {
        case .proceed(let accumulated): return .proceed(accumulated)
        case .stop(let inner): return inner
        }
    }

    override func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Payload) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try tryFold(initial) { (accumulated: Accumulated, payload: Payload) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, payload))
        })
    }
}

/// What a shunt stops an option at.
func optionBranch<Payload>(_ item: Payload?) -> Flow<Payload, Void> {
    guard let payload = item else { return .stop(()) }
    return .proceed(payload)
}

/// What a shunt stops a result at.
func resultBranch<Payload, Failure>(_ item: RustResult<Payload, Failure>) -> Flow<Payload, Failure> {
    switch item {
    case .ok(let payload): return .proceed(payload)
    case .err(let failure): return .stop(failure)
    }
}

extension Iter {
    /// `Vec`'s `FromIterator`. A `TrustedLen` iterator is gathered by a fold, after its hint says
    /// how many, and any other by `next`, its hint asked after its first item.
    public func collectVec() throws(Panic) -> Vec<Item> {
        if trustedLen {
            guard let upper = try sizeHint().1 else { try Panics.raise("capacity overflow") }
            let vector = Vec<Item>.withCapacity(upper)
            try forEach { (item: Item) throws(Panic) in vector.push(item) }
            return vector
        }
        guard let first = try next() else { return Vec() }
        _ = try sizeHint()
        let vector = Vec<Item>(elements: [first])
        while let item = try next() { vector.push(item) }
        return vector
    }

    /// `()`'s `FromIterator`: every item taken by a `for_each`.
    public func collectUnit() throws(Panic) {
        try forEach { (_: Item) throws(Panic) in }
    }

    public func collectOptionVec<Payload>() throws(Panic) -> Vec<Payload>? where Item == Payload? {
        let shunt = Shunt(self, optionBranch)
        let vector = try shunt.collectVec()
        return shunt.residual == nil ? vector : nil
    }

    public func collectResultVec<Payload, Failure>() throws(Panic) -> RustResult<Vec<Payload>, Failure>
    where Item == RustResult<Payload, Failure> {
        let shunt = Shunt(self, resultBranch)
        let vector = try shunt.collectVec()
        if let failure = shunt.residual { return .err(failure) }
        return .ok(vector)
    }

    public func collectOptionUnit() throws(Panic) -> Void? where Item == Void? {
        let shunt = Shunt(self, optionBranch)
        try shunt.collectUnit()
        return shunt.residual == nil ? () : nil
    }

    public func collectResultUnit<Failure>() throws(Panic) -> RustResult<Void, Failure>
    where Item == RustResult<Void, Failure> {
        let shunt = Shunt(self, resultBranch)
        try shunt.collectUnit()
        if let failure = shunt.residual { return .err(failure) }
        return .ok(())
    }

    /// `Sum` and `Product` of options: the fold of a shunt, which ends at the first `None`.
    public func foldSome<Payload>(_ initial: Payload, _ combine: (Payload, Payload) throws(Panic) -> Payload)
        throws(Panic) -> Payload? where Item == Payload?
    {
        let shunt = Shunt(self, optionBranch)
        let total = try shunt.fold(initial, combine)
        return shunt.residual == nil ? total : nil
    }

    /// `Sum` and `Product` of results: the fold of a shunt, which ends at the first `Err`.
    public func foldOk<Payload, Failure>(
        _ initial: Payload, _ combine: (Payload, Payload) throws(Panic) -> Payload
    ) throws(Panic) -> RustResult<Payload, Failure> where Item == RustResult<Payload, Failure> {
        let shunt = Shunt(self, resultBranch)
        let total = try shunt.fold(initial, combine)
        if let failure = shunt.residual { return .err(failure) }
        return .ok(total)
    }
}

/// `String`'s `FromIterator`, by what each item is: characters are pushed after the hint
/// reserves for them, text is pushed, and strings extend the first of them.
extension Iter where Item == Unicode.Scalar {
    public func collectString() throws(Panic) -> RustString {
        let text = RustString()
        _ = try sizeHint()
        try forEach { (character: Unicode.Scalar) throws(Panic) in text.push(character) }
        return text
    }
}

extension Iter where Item == Str {
    public func collectString() throws(Panic) -> RustString {
        let text = RustString()
        try forEach { (part: Str) throws(Panic) in text.pushStr(part) }
        return text
    }
}

extension Iter where Item == RustString {
    public func collectString() throws(Panic) -> RustString {
        guard let first = try next() else { return RustString() }
        try forEach { (part: RustString) throws(Panic) in first.pushStr(part.str) }
        return first
    }
}

extension Iter {
    public func collectOptionString() throws(Panic) -> RustString? where Item == Unicode.Scalar? {
        let shunt = Shunt(self, optionBranch)
        let text = try shunt.collectString()
        return shunt.residual == nil ? text : nil
    }

    public func collectResultString<Failure>() throws(Panic) -> RustResult<RustString, Failure>
    where Item == RustResult<Unicode.Scalar, Failure> {
        let shunt = Shunt(self, resultBranch)
        let text = try shunt.collectString()
        if let failure = shunt.residual { return .err(failure) }
        return .ok(text)
    }
}

extension Iter {
    public func collectOptionString() throws(Panic) -> RustString? where Item == Str? {
        let shunt = Shunt(self, optionBranch)
        let text = try shunt.collectString()
        return shunt.residual == nil ? text : nil
    }

    public func collectResultString<Failure>() throws(Panic) -> RustResult<RustString, Failure>
    where Item == RustResult<Str, Failure> {
        let shunt = Shunt(self, resultBranch)
        let text = try shunt.collectString()
        if let failure = shunt.residual { return .err(failure) }
        return .ok(text)
    }
}

extension Iter {
    public func collectOptionString() throws(Panic) -> RustString? where Item == RustString? {
        let shunt = Shunt(self, optionBranch)
        let text = try shunt.collectString()
        return shunt.residual == nil ? text : nil
    }

    public func collectResultString<Failure>() throws(Panic) -> RustResult<RustString, Failure>
    where Item == RustResult<RustString, Failure> {
        let shunt = Shunt(self, resultBranch)
        let text = try shunt.collectString()
        if let failure = shunt.residual { return .err(failure) }
        return .ok(text)
    }
}

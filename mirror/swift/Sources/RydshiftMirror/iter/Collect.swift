// `FromIterator`, and the `Sum` and `Product` of options and results, as Rust's step what they
// gather.

/// Rust's `GenericShunt`: the payloads of an iterator of options or results, until one is a
/// `None` or an `Err`, which it keeps. Each item is taken by a `try_fold` of the source.
final class Shunt<Source, Payload, Residual>: Iter<Payload> {
    let source: Iter<Source>
    let branch: (Source) -> Flow<Payload, Residual>
    var residual: Residual?

    /// A payload is dropped as the item of the source that holds it, which `holding` makes.
    init(
        _ source: Iter<Source>, _ branch: @escaping (Source) -> Flow<Payload, Residual>,
        _ holding: @escaping (Payload) -> Source
    ) {
        self.source = source
        self.branch = branch
        super.init()
        if let dropSource = source.dropItem {
            dropItem = { (payload: Payload) throws(Panic) in try dropSource(holding(payload)) }
        }
    }

    override func drop() throws(Panic) {
        try source.drop()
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

/// What holds an option's payload.
func someOf<Payload>(_ payload: Payload) -> Payload? { payload }

/// What holds a result's payload.
func okOf<Payload, Failure>(_ payload: Payload) -> RustResult<Payload, Failure> { .ok(payload) }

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
    /// What `body` gives, the iterator dropped as a panic of it unwinds: a step of a function of
    /// Rust's that the iterator is a parameter of.
    func owning<Result>(_ body: () throws(Panic) -> Result) throws(Panic) -> Result {
        do {
            return try body()
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try drop() }
            throw panic
        }
    }

    /// Drops what `vector` gathered of its items, as a vector drops its elements.
    func abandon(_ vector: Vec<Item>) throws(Panic) {
        if let dropItem { try Panics.dropAll(vector.elements, dropItem) }
    }

    /// `gather`, which pushes onto `vector`; a panic of it drops the iterator, then what was
    /// gathered, as they unwind out of `Vec::from_iter`.
    func gathering(_ vector: Vec<Item>, _ gather: () throws(Panic) -> Void) throws(Panic) {
        do {
            try gather()
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Panics.withCleanup({ () throws(Panic) in try drop() }) { () throws(Panic) in try abandon(vector) }
            }
            throw panic
        }
    }

    /// `Vec`'s `FromIterator`. A `TrustedLen` iterator is gathered by a fold, after its hint says
    /// how many, and any other by `next`, its hint asked after its first item. The iterator is
    /// dropped once it is gathered.
    public func collectVec() throws(Panic) -> Vec<Item> {
        if trustedLen {
            guard let upper = try owning({ () throws(Panic) in try sizeHint().1 }) else {
                try owning {
                    () throws(Panic) in
                    try Panics.raise("capacity overflow", at: StdLocations.current.collections.capacityOverflow)
                }
            }
            let vector = Vec<Item>.withCapacity(upper)
            try gathering(vector) { () throws(Panic) in try forEach { (item: Item) throws(Panic) in vector.push(item) } }
            try drop()
            return vector
        }
        guard let first = try owning({ () throws(Panic) in try next() }) else {
            try drop()
            return Vec()
        }
        _ = try owning { () throws(Panic) in try guarding(first) { () throws(Panic) in try sizeHint() } }
        let vector = Vec<Item>(elements: [first])
        try gathering(vector) { () throws(Panic) in
            while let item = try next() { vector.push(item) }
        }
        try drop()
        return vector
    }

    /// `()`'s `FromIterator`: every item taken by a `for_each`.
    public func collectUnit() throws(Panic) {
        try forEach { (_: Item) throws(Panic) in }
    }

    /// `try_process`: what the shunt gathered, which is dropped once the iterator is where it
    /// stopped at a `None`.
    public func collectOptionVec<Payload>() throws(Panic) -> Vec<Payload>? where Item == Payload? {
        let shunt = Shunt(self, optionBranch, someOf)
        let vector = try shunt.collectVec()
        guard shunt.residual == nil else {
            try shunt.abandon(vector)
            return nil
        }
        return vector
    }

    public func collectResultVec<Payload, Failure>() throws(Panic) -> RustResult<Vec<Payload>, Failure>
    where Item == RustResult<Payload, Failure> {
        let shunt = Shunt(self, resultBranch, okOf)
        let vector = try shunt.collectVec()
        if let failure = shunt.residual {
            try shunt.abandon(vector)
            return .err(failure)
        }
        return .ok(vector)
    }

    /// `try_process` into what `gather` builds of the payloads, a collection of
    /// `std::collections`: `None` at the first `None`, what it built dropped by `abandon` once the
    /// iterator is where it stopped.
    public func collectOption<Payload, Gathered>(
        _ gather: (Iter<Payload>) throws(Panic) -> Gathered, _ abandon: ((Gathered) throws(Panic) -> Void)?
    ) throws(Panic) -> Gathered? where Item == Payload? {
        let shunt = Shunt(self, optionBranch, someOf)
        let gathered = try gather(shunt)
        guard shunt.residual == nil else {
            try abandon?(gathered)
            return nil
        }
        return gathered
    }

    /// `try_process` into what `gather` builds of what is `Ok`, until one is an `Err`.
    public func collectResult<Payload, Failure, Gathered>(
        _ gather: (Iter<Payload>) throws(Panic) -> Gathered, _ abandon: ((Gathered) throws(Panic) -> Void)?
    ) throws(Panic) -> RustResult<Gathered, Failure> where Item == RustResult<Payload, Failure> {
        let shunt = Shunt(self, resultBranch, okOf)
        let gathered = try gather(shunt)
        if let failure = shunt.residual {
            try abandon?(gathered)
            return .err(failure)
        }
        return .ok(gathered)
    }

    public func collectOptionUnit() throws(Panic) -> Void? where Item == Void? {
        let shunt = Shunt(self, optionBranch, someOf)
        try shunt.collectUnit()
        return shunt.residual == nil ? () : nil
    }

    public func collectResultUnit<Failure>() throws(Panic) -> RustResult<Void, Failure>
    where Item == RustResult<Void, Failure> {
        let shunt = Shunt(self, resultBranch, okOf)
        try shunt.collectUnit()
        if let failure = shunt.residual { return .err(failure) }
        return .ok(())
    }

    /// `Sum` and `Product` of numbers: a fold that takes the iterator, which is dropped as the
    /// fold ends or unwinds, with whatever it still holds, as Rust's `fold` takes it by value.
    public func accumulate<Total>(_ initial: Total, _ combine: (Total, Item) throws(Panic) -> Total)
        throws(Panic) -> Total
    {
        try Panics.withCleanup(
            { () throws(Panic) in try fold(initial, combine) }, { () throws(Panic) in try drop() })
    }

    /// `Sum` and `Product` of options: the fold of a shunt, which ends at the first `None`, the
    /// iterator dropped with the shunt before the `None` is told.
    public func foldSome<Payload>(_ initial: Payload, _ combine: (Payload, Payload) throws(Panic) -> Payload)
        throws(Panic) -> Payload? where Item == Payload?
    {
        let shunt = Shunt(self, optionBranch, someOf)
        let total = try shunt.accumulate(initial, combine)
        return shunt.residual == nil ? total : nil
    }

    /// `Sum` and `Product` of results: the fold of a shunt, which ends at the first `Err`.
    public func foldOk<Payload, Failure>(
        _ initial: Payload, _ combine: (Payload, Payload) throws(Panic) -> Payload
    ) throws(Panic) -> RustResult<Payload, Failure> where Item == RustResult<Payload, Failure> {
        let shunt = Shunt(self, resultBranch, okOf)
        let total = try shunt.accumulate(initial, combine)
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
        let shunt = Shunt(self, optionBranch, someOf)
        let text = try shunt.collectString()
        return shunt.residual == nil ? text : nil
    }

    public func collectResultString<Failure>() throws(Panic) -> RustResult<RustString, Failure>
    where Item == RustResult<Unicode.Scalar, Failure> {
        let shunt = Shunt(self, resultBranch, okOf)
        let text = try shunt.collectString()
        if let failure = shunt.residual { return .err(failure) }
        return .ok(text)
    }
}

extension Iter {
    public func collectOptionString() throws(Panic) -> RustString? where Item == Str? {
        let shunt = Shunt(self, optionBranch, someOf)
        let text = try shunt.collectString()
        return shunt.residual == nil ? text : nil
    }

    public func collectResultString<Failure>() throws(Panic) -> RustResult<RustString, Failure>
    where Item == RustResult<Str, Failure> {
        let shunt = Shunt(self, resultBranch, okOf)
        let text = try shunt.collectString()
        if let failure = shunt.residual { return .err(failure) }
        return .ok(text)
    }
}

extension Iter {
    public func collectOptionString() throws(Panic) -> RustString? where Item == RustString? {
        let shunt = Shunt(self, optionBranch, someOf)
        let text = try shunt.collectString()
        return shunt.residual == nil ? text : nil
    }

    public func collectResultString<Failure>() throws(Panic) -> RustResult<RustString, Failure>
    where Item == RustResult<RustString, Failure> {
        let shunt = Shunt(self, resultBranch, okOf)
        let text = try shunt.collectString()
        if let failure = shunt.residual { return .err(failure) }
        return .ok(text)
    }
}

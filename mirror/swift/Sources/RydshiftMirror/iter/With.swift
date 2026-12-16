/// `iter::once_with` and `iter::repeat_with`: what a closure makes, once or every time, as Rust's
/// `OnceWith` and `RepeatWith` call it. A closure that a clone remakes is held as its `Owning`.

/// `OnceWith`: what its closure makes, once, the closure let go of as it is called.
public final class OnceWith<Item>: Iter<Item> {
    var make: (() throws(Panic) -> Item)?
    /// The closure as its `Owning`, where a clone remakes it, which the call drops as it ends.
    var remaking: Owning<Item>?

    public init(_ make: @escaping () throws(Panic) -> Item) {
        self.make = make
        remaking = nil
    }

    public init(_ remaking: Owning<Item>) {
        make = { () throws(Panic) in try remaking.call() }
        self.remaking = remaking
    }

    /// A closure that tracks its caller, handed the line `next` calls it from, through `FnOnce`.
    public convenience init(_ located: @escaping (Location, Location) throws(Panic) -> Item) {
        self.init { () throws(Panic) in
            try located(StdLocations.current.iterators.onceWithNextCalled, StdLocations.current.library.fnOnceCallOnce)
        }
    }

    /// A clone's: the closure it still holds, remade, or none once it was called.
    init(cloning original: OnceWith<Item>) throws(Panic) {
        make = original.make
        remaking = nil
        if original.make != nil, let held = original.remaking {
            let remade = try held.cloned()
            make = { () throws(Panic) in try remade.call() }
            remaking = remade
        }
    }

    override func nextImpl() throws(Panic) -> Item? {
        guard let call = make else { return nil }
        make = nil
        guard let held = remaking else { return try call() }
        remaking = nil
        return try Panics.withCleanup({ () throws(Panic) in try call() }) { () throws(Panic) in try held.drop() }
    }

    override func nextBackImpl() throws(Panic) -> Item? { try nextImpl() }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        let left: Swift.UInt = make == nil ? 0 : 1
        return (left, left)
    }

    override func lenImpl() throws(Panic) -> Swift.UInt { make == nil ? 0 : 1 }
    override var trustedLenImpl: Swift.Bool { true }

    /// The drop: the closure, where it still holds it.
    override func dropImpl() throws(Panic) {
        guard make != nil else { return }
        make = nil
        if let held = remaking {
            remaking = nil
            try held.drop()
        } else {
            try dropClosure()
        }
    }

    /// `#[derive(Clone)]`: a clone of the closure it still holds.
    public enum Clone: CloneWitness {
        public typealias Value = OnceWith<Item>

        public static func clone(_ value: OnceWith<Item>, at location: Location) throws(Panic) -> OnceWith<Item> {
            try OnceWith(cloning: value).dropsAs(value)
        }
    }

    /// `OnceWith(Some(_))` while it holds its closure, `OnceWith(None)` once called.
    public enum Debug: DebugWitness {
        public typealias Value = OnceWith<Item>

        public static func fmt(_ value: OnceWith<Item>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str(value.make == nil ? "OnceWith(None)" : "OnceWith(Some(_))"))
        }
    }
}

/// `RepeatWith`: what its closure makes, each time it is asked.
public final class RepeatWith<Item>: Iter<Item> {
    let make: () throws(Panic) -> Item
    let remaking: Owning<Item>?
    /// A closure that tracks its caller, handed where each method calls it.
    var located: ((Location, Location) throws(Panic) -> Item)? = nil

    public init(_ make: @escaping () throws(Panic) -> Item) {
        self.make = make
        remaking = nil
    }

    public init(_ remaking: Owning<Item>) {
        make = { () throws(Panic) in try remaking.call() }
        self.remaking = remaking
    }

    public convenience init(_ located: @escaping (Location, Location) throws(Panic) -> Item) {
        self.init(unsited(located))
        self.located = located
    }

    override func nextImpl() throws(Panic) -> Item? { try sited(make, located, at: StdLocations.current.iterators.repeatWithNextCalled)() }

    /// As Rust's: a loop of its closure, which only the fold ends.
    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        let make = sited(self.make, located, at: StdLocations.current.iterators.repeatWithTryFoldCalled)
        var accumulated = initial
        while true {
            switch try folder(accumulated, try make()) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
        }
    }
    override func sizeHintImpl() throws(Panic) -> SizeHint { (Swift.UInt.max, nil) }
    override var trustedLenImpl: Swift.Bool { true }

    /// The drop: the closure, where it owns a value with a destructor.
    override func dropImpl() throws(Panic) {
        if let remaking { try remaking.drop() } else { try dropClosure() }
    }

    /// `#[derive(Clone)]`: a clone of its closure.
    public enum Clone: CloneWitness {
        public typealias Value = RepeatWith<Item>

        public static func clone(_ value: RepeatWith<Item>, at location: Location) throws(Panic) -> RepeatWith<Item> {
            if let remaking = value.remaking {
                return RepeatWith(try remaking.cloned()).dropsAs(value)
            }
            if let located = value.located {
                return RepeatWith(located).dropsAs(value)
            }
            return RepeatWith(value.make).dropsAs(value)
        }
    }

    /// `RepeatWith { .. }`.
    public enum Debug: DebugWitness {
        public typealias Value = RepeatWith<Item>

        public static func fmt(_ value: RepeatWith<Item>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("RepeatWith")).finishNonExhaustive()
        }
    }
}

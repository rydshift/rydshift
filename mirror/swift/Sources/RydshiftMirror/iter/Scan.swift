// `scan`, which steps as `map_while` does, through a closure handed the state it holds.

/// The state a scan holds, which its closure changes through a `&mut`.
final class ScanState<State> {
    var state: State

    init(_ state: State) {
        self.state = state
    }
}

/// `scan`: each item handed to the closure with the state, which it may change, until the closure
/// gives `None`, as `map_while` stops.
public final class ScanIter<Source, State, Item>: Iter<Item> {
    let held: ScanState<State>
    let step: (MutRef<State>, Source) throws(Panic) -> Item?
    let mapped: MapWhileIter<Source, Item>

    init(_ source: Iter<Source>, _ state: State, _ step: @escaping (MutRef<State>, Source) throws(Panic) -> Item?) {
        let held = ScanState(state)
        let place = MutRef(get: { held.state }, set: { (written: State) in held.state = written })
        self.held = held
        self.step = step
        mapped = MapWhileIter(source) { (value: Source) throws(Panic) in try step(place, value) }
    }

    /// The drop: what it adapts, then the closure, as its Rust type's fields drop; a state with a
    /// destructor is never scanned.
    override public func drop() throws(Panic) {
        try dropAdapted(mapped.source)
    }

    override public func next() throws(Panic) -> Item? { try mapped.next() }
    override public func sizeHint() throws(Panic) -> SizeHint { try mapped.sizeHint() }

    override public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try mapped.tryFold(initial, folder)
    }

    override public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try mapped.fold(initial, folder)
    }
}

extension ScanIter {
    /// `Scan<I, St, F>` derives `Clone`: what it adapts, then its closure, which is itself, then
    /// its state; the clone made first is dropped as a later one panics.
    public enum Clone<SourceClone: CloneWitness, StateClone: CloneWitness>: CloneWitness
    where SourceClone.Value == Iter<Source>, StateClone.Value == State {
        public typealias Value = ScanIter<Source, State, Item>

        public static func clone(_ value: ScanIter<Source, State, Item>) throws(Panic) -> ScanIter<Source, State, Item> {
            let source = try SourceClone.clone(value.mapped.source)
            let state = try source.whileHeld { () throws(Panic) in try StateClone.clone(value.held.state) }
            return ScanIter(source, state, value.step).dropsAs(value)
        }
    }
}

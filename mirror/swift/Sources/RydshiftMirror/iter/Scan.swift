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
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlaceImpl: VecBuffer? { mapped.inPlace }

    let held: ScanState<State>
    let step: (MutRef<State>, Source) throws(Panic) -> Item?
    let mapped: MapWhileIter<Source, Item>
    let remaking: Owning<MutRef<State>, Source, Item?>?
    let dropState: ((State) throws(Panic) -> Void)?
    /// A closure that tracks its caller, handed where each method calls it.
    var located: ((MutRef<State>, Source, Location, Location) throws(Panic) -> Item?)? = nil

    init(
        _ source: Iter<Source>, _ state: State,
        _ step: @escaping (MutRef<State>, Source) throws(Panic) -> Item?,
        _ dropState: ((State) throws(Panic) -> Void)? = nil
    ) {
        let held = ScanState(state)
        let place = MutRef(get: { held.state }, set: { (written: State) in held.state = written })
        self.held = held
        self.step = step
        remaking = nil
        self.dropState = dropState
        mapped = MapWhileIter(source, calling: .scan) { (value: Source) throws(Panic) in try step(place, value) }
    }

    init(
        _ source: Iter<Source>, _ state: State,
        _ remaking: Owning<MutRef<State>, Source, Item?>,
        _ dropState: ((State) throws(Panic) -> Void)? = nil
    ) {
        let held = ScanState(state)
        let place = MutRef(get: { held.state }, set: { (written: State) in held.state = written })
        self.held = held
        step = { (state: MutRef<State>, value: Source) throws(Panic) in try remaking.call(state, value) }
        self.remaking = remaking
        self.dropState = dropState
        mapped = MapWhileIter(source, calling: .scan) { (value: Source) throws(Panic) in try remaking.call(place, value) }
    }

    convenience init(
        _ source: Iter<Source>, _ state: State,
        located: @escaping (MutRef<State>, Source, Location, Location) throws(Panic) -> Item?,
        _ dropState: ((State) throws(Panic) -> Void)? = nil
    ) {
        self.init(source, state, unsited(located), dropState)
        self.located = located
        let held = self.held
        let place = MutRef(get: { held.state }, set: { (written: State) in held.state = written })
        mapped.located = { (value: Source, caller: Location, traitCaller: Location) throws(Panic) in
            try located(place, value, caller, traitCaller)
        }
    }

    /// The drop: what it adapts, then the closure, then its state, as its Rust fields drop.
    override func dropImpl() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try mapped.source.drop() }) { () throws(Panic) in
            try Panics.withCleanup({ () throws(Panic) in
                if let remaking { try remaking.drop() } else { try dropClosure() }
            }) { () throws(Panic) in
                try dropState?(held.state)
            }
        }
    }

    override func nextImpl() throws(Panic) -> Item? { try mapped.next() }
    override func sizeHintImpl() throws(Panic) -> SizeHint { try mapped.sizeHint() }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try mapped.tryFold(initial, folder)
    }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try mapped.fold(initial, folder)
    }
}

extension ScanIter {
    /// `Scan<I, St, F>` derives `Clone`: what it adapts, then its closure, which is itself where
    /// it holds nothing a clone copies, then its state; those made are dropped, the last first,
    /// as a later one panics.
    public enum Clone<SourceClone: CloneWitness, StateClone: CloneWitness>: CloneWitness
    where SourceClone.Value == Iter<Source>, StateClone.Value == State {
        public typealias Value = ScanIter<Source, State, Item>

        public static func clone(_ value: ScanIter<Source, State, Item>, at location: Location) throws(Panic) -> ScanIter<Source, State, Item> {
            let source = try SourceClone.clone(
                value.mapped.source, at: StdLocations.current.iterators.scanClone)
            return try source.whileHeld { () throws(Panic) in
                guard let remaking = value.remaking else {
                    let state = try StateClone.clone(
                        value.held.state, at: StdLocations.current.iterators.scanCloneState)
                if let located = value.located {
                    return ScanIter(source, state, located: located, value.dropState).dropsAs(value)
                }
                return ScanIter(source, state, value.step, value.dropState).dropsAs(value)
                }
                let closure = try remaking.cloned()
                let state: State
                do throws(Panic) {
                    state = try StateClone.clone(
                        value.held.state, at: StdLocations.current.iterators.scanCloneState)
                } catch let panic {
                    Panics.unwinding(panic) { () throws(Panic) in try closure.drop() }
                    throw panic
                }
                return ScanIter(source, state, closure, value.dropState).dropsAs(value)
            }
        }
    }
}

/// `slice::chunk_by` and `chunk_by_mut`: the runs of a slice whose neighbours the predicate joins,
/// each found from either end as it is asked for, the predicate handed each pair of neighbours in
/// the order Rust's hands them. `Piece` is what a run is: a shared slice or a window changed in
/// place.
public final class ChunkBy<Held, Piece>: Iter<Piece> {
    let element: (Swift.Int) -> Held
    let piece: (Swift.Int, Swift.Int) -> Piece
    let joins: SlicePredicate<Held, Held>
    let lending: SliceRuns<Held, Piece>.Lending
    var start: Swift.Int
    var end: Swift.Int

    init(
        count: Swift.Int, element: @escaping (Swift.Int) -> Held,
        piece: @escaping (Swift.Int, Swift.Int) -> Piece, joins: SlicePredicate<Held, Held>,
        lending: SliceRuns<Held, Piece>.Lending
    ) {
        self.element = element
        self.piece = piece
        self.joins = joins
        self.lending = lending
        start = 0
        end = count
    }

    override func nextImpl() throws(Panic) -> Piece? {
        guard start < end else { return nil }
        let called = lending == .shared ? StdLocations.current.iterators.chunkByNextCalled : StdLocations.current.iterators.chunkByMutNextCalled
        var length = 1
        while start + length < end, try joins.call(element(start + length - 1), element(start + length), at: called) {
            length += 1
        }
        let run = piece(start, start + length)
        start += length
        return run
    }

    override func nextBackImpl() throws(Panic) -> Piece? {
        guard start < end else { return nil }
        let called = lending == .shared ? StdLocations.current.iterators.chunkByNextBackCalled : StdLocations.current.iterators.chunkByMutNextBackCalled
        var length = 1
        while end - length > start, try joins.call(element(end - length - 1), element(end - length), at: called) {
            length += 1
        }
        let run = piece(end - length, end)
        end -= length
        return run
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        start < end ? (1, Swift.UInt(end - start)) : (0, 0)
    }

    /// Rust's steps from the back for the last run.
    override func lastImpl() throws(Panic) -> Piece? { try nextBackImpl() }

    /// The drop: the predicate, where it owns a value with a destructor.
    override func dropImpl() throws(Panic) {
        try joins.drop()
        try dropClosure()
    }

    /// `Clone` of `ChunkBy`: where it is, with a clone of its predicate.
    public enum Clone: CloneWitness {
        public typealias Value = ChunkBy<Held, Piece>

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            let copy = ChunkBy(
                count: 0, element: value.element, piece: value.piece, joins: try value.joins.cloned(),
                lending: value.lending)
            copy.start = value.start
            copy.end = value.end
            return copy.dropsAs(value)
        }
    }

    /// `ChunkBy { slice }`, or `ChunkByMut`: what it has left of the slice.
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Held {
        public typealias Value = ChunkBy<Held, Piece>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let name: StaticString =
                switch value.lending {
                case .shared: "ChunkBy"
                case .mutable: "ChunkByMut"
                }
            let left = ArraySlice((value.start..<value.end).map(value.element))
            return try Formatter.debugStruct(
                formatter, Str(name), [(Str("slice"), debugValue(left, Slices<Held>.Debug<Element>.self))])
        }
    }
}

extension Slices {
    public static func chunkBy(
        _ slice: ArraySlice<Held>, _ joins: SlicePredicate<Held, Held>
    ) -> ChunkBy<Held, ArraySlice<Held>> {
        let base = slice.startIndex
        return ChunkBy(
            count: slice.count, element: { (index: Swift.Int) in slice[base + index] },
            piece: { (from: Swift.Int, to: Swift.Int) in slice[(base + from)..<(base + to)] }, joins: joins,
            lending: .shared)
    }
}

extension MutSlice {
    public func chunkByMut(_ joins: SlicePredicate<Subject, Subject>) -> ChunkBy<Subject, MutSlice<Subject>> {
        ChunkBy(
            count: count, element: { (index: Swift.Int) in self[index] },
            piece: { (from: Swift.Int, to: Swift.Int) in self.window(from..<to) }, joins: joins, lending: .mutable)
    }
}

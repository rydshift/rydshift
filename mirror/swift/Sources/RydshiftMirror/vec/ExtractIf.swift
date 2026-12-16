/// `Vec::extract_if`: what the closure picks of a range of the vector, taken out as the iterator
/// steps. Rust's moves what it keeps into the gaps as it goes and the rest once it is dropped; this
/// takes each pick out at once, which leaves the vector as Rust's leaves it at every step.
public final class ExtractIf<Held>: Iter<Held> {
    let vector: Vec<Held>
    /// Whether the closure picks the element at a position, which it is handed the line of.
    let picks: (Swift.Int, Location) throws(Panic) -> Swift.Bool
    /// Where the next element to ask about is, and where the range ends.
    var index: Swift.Int
    var end: Swift.Int

    init(
        _ vector: Vec<Held>, _ positions: Swift.Range<Swift.Int>,
        _ picks: @escaping (Swift.Int, Location) throws(Panic) -> Swift.Bool
    ) {
        self.vector = vector
        self.picks = picks
        index = positions.lowerBound
        end = positions.upperBound
    }

    override func nextImpl() throws(Panic) -> Held? {
        while index < end {
            // The index moves only once the closure returns, so one that panics leaves its element.
            if try picks(index, StdLocations.current.iterators.vecExtractIfNextCalled) {
                end -= 1
                return vector.elements.remove(at: index)
            }
            index += 1
        }
        return nil
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        (0, Swift.UInt(end - index))
    }

    /// `ExtractIf { retained, remainder, skipped_tail, .. }`.
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Held {
        public typealias Value = ExtractIf<Held>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let held = value.vector.elements
            let part = { (range: Swift.Range<Swift.Int>) in
                debugValue(held[range], Slices<Held>.Debug<Element>.self)
            }
            return try DebugStruct(formatter, Str("ExtractIf"))
                .field("retained", part(0..<value.index))
                .field("remainder", part(value.index..<value.end))
                .field("skipped_tail", part(value.end..<held.count))
                .finishNonExhaustive()
        }
    }
}

extension Vec {
    func extracting<Bounds: SliceBounds>(
        _ range: Bounds, _ picks: @escaping (Swift.Int, Location) throws(Panic) -> Swift.Bool
    ) throws(Panic) -> ExtractIf<Held> {
        let positions = try range.positions(elements.count, at: StdLocations.current.collections.vecExtractIfRange)
        return ExtractIf(self, positions, picks)
    }

    /// `extract_if`, the closure handed the place of each element it is asked about.
    public func extractIf<Bounds: SliceBounds>(
        _ range: Bounds, _ pick: @escaping (MutRef<Held>) throws(Panic) -> Swift.Bool
    ) throws(Panic) -> ExtractIf<Held> {
        try extracting(range) { (place: Swift.Int, _: Location) throws(Panic) in try pick(self.placed(place)) }
    }

    /// `extract_if` of what is changed in place, the closure handed each element itself.
    public func extractIfValue<Bounds: SliceBounds>(
        _ range: Bounds, _ pick: @escaping (Held) throws(Panic) -> Swift.Bool
    ) throws(Panic) -> ExtractIf<Held> {
        try extracting(range) { (place: Swift.Int, _: Location) throws(Panic) in try pick(self.elements[place]) }
    }

    /// `extract_if` of a closure that tracks its caller, handed the line of `ExtractIf::next`.
    public func extractIf<Bounds: SliceBounds>(
        _ range: Bounds, _ pick: @escaping (MutRef<Held>, Location, Location) throws(Panic) -> Swift.Bool
    ) throws(Panic) -> ExtractIf<Held> {
        try extracting(range) { (place: Swift.Int, called: Location) throws(Panic) in
            try pick(self.placed(place), called, StdLocations.current.library.fnMutCallMut)
        }
    }

    public func extractIfValue<Bounds: SliceBounds>(
        _ range: Bounds, _ pick: @escaping (Held, Location, Location) throws(Panic) -> Swift.Bool
    ) throws(Panic) -> ExtractIf<Held> {
        try extracting(range) { (place: Swift.Int, called: Location) throws(Panic) in
            try pick(self.elements[place], called, StdLocations.current.library.fnMutCallMut)
        }
    }

    /// The place of the element at `place`.
    func placed(_ place: Swift.Int) -> MutRef<Held> {
        MutRef(get: { self.elements[place] }, set: { value in self.elements[place] = value })
    }
}

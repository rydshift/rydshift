/// What a slice is split or cut by: a predicate the program shares, or one that owns what it
/// captured, which a clone of the iterator remakes and its drop drops.
public struct SlicePredicate<each Argument> {
    let judge: Owning<repeat each Argument, Swift.Bool>
    /// A predicate that tracks its caller, handed the line of each of the library's calls and the
    /// line of the `FnMut` method, first: a function type takes nothing after a pack.
    let located: ((Location, Location, repeat each Argument) throws(Panic) -> Swift.Bool)?

    public init(_ call: @escaping (repeat each Argument) throws(Panic) -> Swift.Bool) {
        judge = Owning(call, drop: nil)
        located = nil
    }

    public init(_ judge: Owning<repeat each Argument, Swift.Bool>) {
        self.judge = judge
        located = nil
    }

    init(located: @escaping (Location, Location, repeat each Argument) throws(Panic) -> Swift.Bool) {
        judge = Owning({ (argument: repeat each Argument) throws(Panic) in
            try located(
                StdLocations.current.iterators.mapClosureCall, StdLocations.current.library.fnMutCallMut,
                repeat each argument)
        }, drop: nil)
        self.located = located
    }

    /// Calls it where the library's code at `site` calls it.
    func call(_ argument: repeat each Argument, at site: Location) throws(Panic) -> Swift.Bool {
        if let located { return try located(site, StdLocations.current.library.fnMutCallMut, repeat each argument) }
        return try judge.call(repeat each argument)
    }

    /// `Clone` of the predicate: remade from clones of what it owns, or shared.
    func cloned() throws(Panic) -> SlicePredicate<repeat each Argument> {
        if let located { return SlicePredicate<repeat each Argument>(located: located) }
        return SlicePredicate<repeat each Argument>(try judge.cloned())
    }

    /// Drops what it owns, the first time.
    func drop() throws(Panic) {
        try judge.drop()
    }
}

/// A predicate of one element that tracks its caller, which takes the locations after it.
public func sitedPredicate<Argument>(
    _ located: @escaping (Argument, Location, Location) throws(Panic) -> Swift.Bool
) -> SlicePredicate<Argument> {
    SlicePredicate(located: { (site: Location, library: Location, argument: Argument) throws(Panic) in
        try located(argument, site, library)
    })
}

/// A predicate of two elements that tracks its caller, as `chunk_by`'s.
public func sitedPredicate<First, Second>(
    _ located: @escaping (First, Second, Location, Location) throws(Panic) -> Swift.Bool
) -> SlicePredicate<First, Second> {
    SlicePredicate(located: { (site: Location, library: Location, first: First, second: Second) throws(Panic) in
        try located(first, second, site, library)
    })
}

/// `slice::Split` and `slice::SplitInclusive`, shared and mutable: the runs of what is left
/// between the elements a predicate matches, each found as it is asked for, from the front by
/// `next` and from the back by `nextBack`, so the predicate is called in the order Rust's calls
/// it. `Piece` is what a run is: a shared slice or a window changed in place.
public final class SliceRuns<Held, Piece>: Iter<Piece> {
    /// How the runs between matches are cut.
    enum Cut {
        case split
        case inclusive
    }

    /// How a run is lent: shared, or as a window changed in place.
    enum Lending {
        case shared
        case mutable
    }

    let element: (Swift.Int) -> Held
    let piece: (Swift.Int, Swift.Int) -> Piece
    let predicate: SlicePredicate<Held>
    let cut: Cut
    let lending: Lending
    var start: Swift.Int
    var end: Swift.Int
    var finished: Swift.Bool

    init(
        count: Swift.Int, element: @escaping (Swift.Int) -> Held,
        piece: @escaping (Swift.Int, Swift.Int) -> Piece,
        predicate: SlicePredicate<Held>, cut: Cut, lending: Lending
    ) {
        self.element = element
        self.piece = piece
        self.predicate = predicate
        self.cut = cut
        self.lending = lending
        start = 0
        end = count
        // An empty slice is one empty run when split, and none when split inclusively.
        finished = cut == .inclusive && count == 0
    }

    /// Where Rust's calls the predicate: in `next`, or in `next_back`.
    func site(backward: Swift.Bool) -> Location {
        let sites = StdLocations.current.iterators
        switch (lending, cut, backward) {
        case (.shared, .split, false): return sites.sliceSplitNextCalled
        case (.shared, .split, true): return sites.sliceSplitNextBackCalled
        case (.shared, .inclusive, false): return sites.sliceSplitInclusiveNextCalled
        case (.shared, .inclusive, true): return sites.sliceSplitInclusiveNextBackCalled
        case (.mutable, .split, false): return sites.sliceSplitMutNextCalled
        case (.mutable, .split, true): return sites.sliceSplitMutNextBackCalled
        case (.mutable, .inclusive, false): return sites.sliceSplitInclusiveMutNextCalled
        case (.mutable, .inclusive, true): return sites.sliceSplitInclusiveMutNextBackCalled
        }
    }

    /// The first position from `from` to before `to` whose element matches.
    func position(_ from: Swift.Int, _ to: Swift.Int) throws(Panic) -> Swift.Int? {
        let called = site(backward: false)
        var index = from
        while index < to {
            if try predicate.call(element(index), at: called) { return index }
            index += 1
        }
        return nil
    }

    /// The last position before `to`, from `from`, whose element matches.
    func lastPosition(_ from: Swift.Int, _ to: Swift.Int) throws(Panic) -> Swift.Int? {
        let called = site(backward: true)
        var index = to - 1
        while index >= from {
            if try predicate.call(element(index), at: called) { return index }
            index -= 1
        }
        return nil
    }

    /// What is left, all of it, which ends the iterator.
    func finish() -> Piece? {
        guard !finished else { return nil }
        finished = true
        return piece(start, end)
    }

    override func nextImpl() throws(Panic) -> Piece? {
        guard !finished else { return nil }
        let found = try position(start, end)
        switch cut {
        case .split:
            guard let found else { return finish() }
            let run = piece(start, found)
            start = found + 1
            return run
        case .inclusive:
            let stop = found.map { value in value + 1 } ?? end
            if stop == end { finished = true }
            let run = piece(start, stop)
            start = stop
            return run
        }
    }

    override func nextBackImpl() throws(Panic) -> Piece? {
        guard !finished else { return nil }
        switch cut {
        case .split:
            guard let found = try lastPosition(start, end) else { return finish() }
            let run = piece(found + 1, end)
            end = found
            return run
        case .inclusive:
            // The last element ends the last run whether or not it matches.
            let remainder = end > start ? end - 1 : end
            let begin = try lastPosition(start, remainder).map { value in value + 1 } ?? start
            if begin == start { finished = true }
            let run = piece(begin, end)
            end = begin
            return run
        }
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        guard !finished else { return (0, 0) }
        let left = Swift.UInt(end - start)
        switch cut {
        case .split: return (1, left + 1)
        case .inclusive: return (1, Swift.max(1, left))
        }
    }

    /// The drop: the predicate, where it owns a value with a destructor.
    override func dropImpl() throws(Panic) {
        try predicate.drop()
        try dropClosure()
    }

    /// A clone at the same place, splitting by the predicate's clone.
    func cloned() throws(Panic) -> SliceRuns<Held, Piece> {
        let copy = SliceRuns(
            count: 0, element: element, piece: piece, predicate: try predicate.cloned(), cut: cut,
            lending: lending)
        copy.start = start
        copy.end = end
        copy.finished = finished
        return copy
    }
}

/// `Split`, `SplitInclusive`, `RSplit`, `SplitN` and `RSplitN`, shared and mutable, over the
/// runs `SliceRuns` cuts: one class, so each is named and cloned alike.
public final class SlicePieces<Held, Piece>: Iter<Piece> {
    let runs: SliceRuns<Held, Piece>
    let backward: Swift.Bool
    /// `splitn`'s count; none for an iterator that gives every run.
    var count: Swift.UInt?

    init(_ runs: SliceRuns<Held, Piece>, backward: Swift.Bool, count: Swift.UInt?) {
        self.runs = runs
        self.backward = backward
        self.count = count
    }

    func step() throws(Panic) -> Piece? {
        backward ? try runs.nextBack() : try runs.next()
    }

    override func nextImpl() throws(Panic) -> Piece? {
        guard let left = count else { return try step() }
        guard left > 0 else { return nil }
        count = left - 1
        return left == 1 ? runs.finish() : try step()
    }

    override func nextBackImpl() throws(Panic) -> Piece? {
        backward ? try runs.next() : try runs.nextBack()
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        let (lower, upper) = try runs.sizeHint()
        guard let left = count else { return (lower, upper) }
        return (Swift.min(left, lower), upper.map { value in Swift.min(left, value) } ?? left)
    }

    override func dropImpl() throws(Panic) { try runs.drop() }

    func cloned() throws(Panic) -> SlicePieces<Held, Piece> {
        SlicePieces(try runs.cloned(), backward: backward, count: count)
    }

    /// `Clone` of `Split`, `SplitInclusive`, `RSplit`, `SplitN` and `RSplitN`: the place it has
    /// reached, with a clone of its predicate.
    public enum Clone: CloneWitness {
        public typealias Value = SlicePieces<Held, Piece>

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            try value.cloned().dropsAs(value)
        }
    }
}

extension Slices {
    /// The runs of `slice` between the elements `matches` says split it.
    static func runs(
        _ slice: ArraySlice<Held>, _ matches: SlicePredicate<Held>,
        _ cut: SliceRuns<Held, ArraySlice<Held>>.Cut
    ) -> SliceRuns<Held, ArraySlice<Held>> {
        let base = slice.startIndex
        return SliceRuns(
            count: slice.count, element: { value in slice[base + value] },
            piece: { value, other in slice[(base + value)..<(base + other)] }, predicate: matches, cut: cut,
            lending: .shared)
    }

    public static func split(
        _ slice: ArraySlice<Held>, _ matches: SlicePredicate<Held>
    ) -> SlicePieces<Held, ArraySlice<Held>> {
        SlicePieces(runs(slice, matches, .split), backward: false, count: nil)
    }

    public static func splitInclusive(
        _ slice: ArraySlice<Held>, _ matches: SlicePredicate<Held>
    ) -> SlicePieces<Held, ArraySlice<Held>> {
        SlicePieces(runs(slice, matches, .inclusive), backward: false, count: nil)
    }

    public static func rsplit(
        _ slice: ArraySlice<Held>, _ matches: SlicePredicate<Held>
    ) -> SlicePieces<Held, ArraySlice<Held>> {
        SlicePieces(runs(slice, matches, .split), backward: true, count: nil)
    }

    public static func splitn(
        _ slice: ArraySlice<Held>, _ count: Swift.UInt,
        _ matches: SlicePredicate<Held>
    ) -> SlicePieces<Held, ArraySlice<Held>> {
        SlicePieces(runs(slice, matches, .split), backward: false, count: count)
    }

    public static func rsplitn(
        _ slice: ArraySlice<Held>, _ count: Swift.UInt,
        _ matches: SlicePredicate<Held>
    ) -> SlicePieces<Held, ArraySlice<Held>> {
        SlicePieces(runs(slice, matches, .split), backward: true, count: count)
    }

    /// `first_chunk`: the first `size` elements as an array, where there are as many.
    public static func firstChunk(_ slice: ArraySlice<Held>, _ size: Swift.UInt) -> [Held]? {
        let length = Swift.Int(clamping: size)
        return slice.count >= length ? Array(slice.prefix(length)) : nil
    }

    /// `last_chunk`: the last `size` elements as an array, where there are as many.
    public static func lastChunk(_ slice: ArraySlice<Held>, _ size: Swift.UInt) -> [Held]? {
        let length = Swift.Int(clamping: size)
        return slice.count >= length ? Array(slice.suffix(length)) : nil
    }

    /// `split_first_chunk`: the first `size` elements as an array, and what follows them.
    public static func splitFirstChunk(
        _ slice: ArraySlice<Held>, _ size: Swift.UInt
    ) -> ([Held], ArraySlice<Held>)? {
        let length = Swift.Int(clamping: size)
        guard slice.count >= length else { return nil }
        return (Array(slice.prefix(length)), slice.dropFirst(length))
    }

    /// `split_last_chunk`: what comes before the last `size` elements, and them as an array.
    public static func splitLastChunk(
        _ slice: ArraySlice<Held>, _ size: Swift.UInt
    ) -> (ArraySlice<Held>, [Held])? {
        let length = Swift.Int(clamping: size)
        guard slice.count >= length else { return nil }
        return (slice.dropLast(length), Array(slice.suffix(length)))
    }

    /// `as_array`: the slice as an array of `size` elements, where that is its length.
    public static func asArray(_ slice: ArraySlice<Held>, _ size: Swift.UInt) -> [Held]? {
        slice.count == Swift.Int(clamping: size) ? Array(slice) : nil
    }
}

extension MutSlice {
    /// The windows of this slice between the elements `matches` says split it.
    func runs(
        _ matches: SlicePredicate<Subject>, _ cut: SliceRuns<Subject, MutSlice<Subject>>.Cut
    ) -> SliceRuns<Subject, MutSlice<Subject>> {
        SliceRuns(
            count: count, element: { value in self[value] }, piece: { value, other in self.window(value..<other) },
            predicate: matches, cut: cut, lending: .mutable)
    }

    public func splitMut(
        _ matches: SlicePredicate<Subject>
    ) -> SlicePieces<Subject, MutSlice<Subject>> {
        SlicePieces(runs(matches, .split), backward: false, count: nil)
    }

    public func splitInclusiveMut(
        _ matches: SlicePredicate<Subject>
    ) -> SlicePieces<Subject, MutSlice<Subject>> {
        SlicePieces(runs(matches, .inclusive), backward: false, count: nil)
    }

    public func rsplitMut(
        _ matches: SlicePredicate<Subject>
    ) -> SlicePieces<Subject, MutSlice<Subject>> {
        SlicePieces(runs(matches, .split), backward: true, count: nil)
    }

    public func splitnMut(
        _ count: Swift.UInt, _ matches: SlicePredicate<Subject>
    ) -> SlicePieces<Subject, MutSlice<Subject>> {
        SlicePieces(runs(matches, .split), backward: false, count: count)
    }

    public func rsplitnMut(
        _ count: Swift.UInt, _ matches: SlicePredicate<Subject>
    ) -> SlicePieces<Subject, MutSlice<Subject>> {
        SlicePieces(runs(matches, .split), backward: true, count: count)
    }
}

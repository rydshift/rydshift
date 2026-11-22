// An iterator lent mutably to generic code that holds what it yields otherwise: the code steps a
// crossing of it (`CrossedAdapters.swift`), whose source is a view of this one's, and this one
// takes back where the crossing stands as the call ends, and with it the borrow. A crossing
// steps nothing of the program's but what this one would, so the two agree on all the code saw.

extension Iter {
    /// A view of it, which steps it: nothing to take back.
    public func takeBack<Other>(
        _ lent: Iter<Other>, _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) {}
}

extension Elements {
    /// Where `lent` stands, and each element it still holds crossed back, as the code may have
    /// written one through its slice.
    public func takeBack<Other>(
        _ lent: Elements<Other>, _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) {
        let start = elements.startIndex
        for position in lent.front..<lent.back {
            elements[start + position] = returning(lent.elements[position])
        }
        front = start + lent.front
        back = start + lent.back
        dequeSplit = lent.dequeSplit.map { (split: Swift.Int) in start + split }
    }
}

extension Peekable {
    /// What `lent` peeked at, crossed back.
    public func takeBack<Other>(
        _ lent: Peekable<Other>, _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) {
        peeked = lent.peeked.map { (held: Other?) in held.map(returning) }
    }
}

extension TakeIter {
    public func takeBack<Other>(
        _ lent: TakeIter<Other>, _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) {
        remaining = lent.remaining
    }
}

extension SkipIter {
    public func takeBack<Other>(
        _ lent: SkipIter<Other>, _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) {
        skipping = lent.skipping
    }
}

extension StepByIter {
    public func takeBack<Other>(
        _ lent: StepByIter<Other>, _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) {
        firstTake = lent.firstTake
    }
}

extension FuseIter {
    /// Whether `lent` let go of what it fused.
    public func takeBack<Other>(
        _ lent: FuseIter<Other>, _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) {
        if lent.source == nil { source = nil }
    }
}

extension ChainIter {
    /// Which of its two halves `lent` let go of.
    public func takeBack<Other>(
        _ lent: ChainIter<Other>, _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) {
        if lent.first == nil { first = nil }
        if lent.second == nil { second = nil }
    }
}

extension EnumerateIter {
    public func takeBack<Other>(
        _ lent: EnumerateIter<Other>, _ toward: @escaping (Source) -> Other, _ returning: @escaping (Other) -> Source
    ) {
        counted = lent.counted
    }
}

extension TakeWhileIter {
    public func takeBack<Other>(
        _ lent: TakeWhileIter<Other>, _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) {
        finished = lent.finished
    }
}

extension SkipWhileIter {
    public func takeBack<Other>(
        _ lent: SkipWhileIter<Other>, _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) {
        skipped = lent.skipped
    }
}

extension ZipIter {
    public func takeBack<OtherLeft, OtherRight>(
        _ lent: ZipIter<OtherLeft, OtherRight>,
        _ leftToward: @escaping (Left) -> OtherLeft, _ leftReturning: @escaping (OtherLeft) -> Left,
        _ rightToward: @escaping (Right) -> OtherRight, _ rightReturning: @escaping (OtherRight) -> Right
    ) {
        index = lent.index
        length = lent.length
    }
}

extension MapIter {
    public func takeBack<OtherSource, Other>(
        _ lent: MapIter<OtherSource, Other>,
        _ sourceToward: @escaping (Source) -> OtherSource, _ sourceReturning: @escaping (OtherSource) -> Source,
        _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) {}
}

extension FilterMapIter {
    public func takeBack<OtherSource, Other>(
        _ lent: FilterMapIter<OtherSource, Other>,
        _ sourceToward: @escaping (Source) -> OtherSource, _ sourceReturning: @escaping (OtherSource) -> Source,
        _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) {}
}

extension RepeatN {
    /// What `lent` still holds, crossed back, and how many it has left.
    public func takeBack<Other>(
        _ lent: RepeatN<Other>, _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) {
        value = lent.value.map(returning)
        remaining = lent.remaining
    }
}

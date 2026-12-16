// Each iterator the runtime holds as a class of its own, crossing a call to generic code that holds
// what it yields otherwise: one of its class made of what it holds crossed, its state kept. What it
// adapts crosses as a view (`CrossedItems.swift`), and each closure it calls is handed what it was
// written for, crossed back.

extension Elements {
    /// Its elements crossed, in one that stands where it stands: how it is read by position, the
    /// buffer of the vector or deque it gives up and where that deque splits, kept. Each step of
    /// the crossing, and each element written through it, is this one's too, as a `&mut` of this
    /// one an object is made of reaches it through a crossing made each time it is read.
    public func crossed<Other>(_ toward: (Item) -> Other, _ returning: @escaping (Other) -> Item) -> Elements<Other> {
        let start = elements.startIndex
        let made = Elements<Other>(elements.map(toward), reading)
        made.front = front - start
        made.back = back - start
        made.buffer = buffer
        made.direct = direct
        made.dequeBuffer = dequeBuffer
        made.dequeHead = dequeHead
        made.dequeSplit = dequeSplit.map { (split: Swift.Int) in split - start }
        crossedDrops(made, returning)
        made.mirror = { [unowned made] (written: Swift.Bool) in
            if written {
                for position in made.front..<made.back {
                    self.elements[start + position] = returning(made.elements[position])
                }
            }
            self.front = start + made.front
            self.back = start + made.back
            self.dequeSplit = made.dequeSplit.map { (split: Swift.Int) in start + split }
        }
        return made
    }
}

extension Peekable {
    /// What it peeks at crossed, over its source crossed.
    public func crossed<Other>(
        _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) -> Peekable<Other> {
        let made = Peekable<Other>(source.crossedItems(toward, returning))
        made.peeked = peeked.map { (held: Item?) in held.map(toward) }
        crossedDrops(made, returning)
        return made
    }
}

extension RevIter {
    public func crossed<Other>(_ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item) -> RevIter<Other> {
        let made = RevIter<Other>(source.crossedItems(toward, returning))
        crossedDrops(made, returning)
        return made
    }
}

extension TakeIter {
    public func crossed<Other>(_ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item) -> TakeIter<Other> {
        let made = TakeIter<Other>(source.crossedItems(toward, returning), remaining)
        crossedDrops(made, returning)
        return made
    }
}

extension SkipIter {
    public func crossed<Other>(_ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item) -> SkipIter<Other> {
        let made = SkipIter<Other>(source.crossedItems(toward, returning), skipping)
        crossedDrops(made, returning)
        return made
    }
}

extension StepByIter {
    public func crossed<Other>(
        _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) -> StepByIter<Other> {
        let made = StepByIter<Other>(source.crossedItems(toward, returning), as: self)
        crossedDrops(made, returning)
        return made
    }
}

extension FuseIter {
    public func crossed<Other>(_ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item) -> FuseIter<Other> {
        let made = FuseIter<Other>(source?.crossedItems(toward, returning), as: self)
        crossedDrops(made, returning)
        return made
    }
}

extension ChainIter {
    public func crossed<Other>(_ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item) -> ChainIter<Other> {
        let made = ChainIter<Other>(
            first?.crossedItems(toward, returning), second?.crossedItems(toward, returning), as: self)
        crossedDrops(made, returning)
        return made
    }
}

extension EnumerateIter {
    /// What it counts crossed, as far through its count.
    public func crossed<Other>(
        _ toward: @escaping (Source) -> Other, _ returning: @escaping (Other) -> Source
    ) -> EnumerateIter<Other> {
        let made = EnumerateIter<Other>(source.crossedItems(toward, returning))
        made.counted = counted
        crossedDrops(made) { (pair: (Swift.UInt, Other)) in (pair.0, returning(pair.1)) }
        return made
    }
}

extension ZipIter {
    public func crossed<OtherLeft, OtherRight>(
        _ leftToward: @escaping (Left) -> OtherLeft, _ leftReturning: @escaping (OtherLeft) -> Left,
        _ rightToward: @escaping (Right) -> OtherRight, _ rightReturning: @escaping (OtherRight) -> Right
    ) -> ZipIter<OtherLeft, OtherRight> {
        let made = ZipIter<OtherLeft, OtherRight>(
            left.crossedItems(leftToward, leftReturning), right.crossedItems(rightToward, rightReturning), as: self)
        crossedDrops(made) { (pair: (OtherLeft, OtherRight)) in (leftReturning(pair.0), rightReturning(pair.1)) }
        return made
    }
}

extension MapIter {
    /// Its source crossed, and its map handed each item of it crossed back and giving what it
    /// gives crossed.
    public func crossed<OtherSource, Other>(
        _ sourceToward: @escaping (Source) -> OtherSource, _ sourceReturning: @escaping (OtherSource) -> Source,
        _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) -> MapIter<OtherSource, Other> {
        let mapper = self.mapper
        let made = MapIter<OtherSource, Other>(source.crossedItems(sourceToward, sourceReturning)) {
            (value: OtherSource) throws(Panic) -> Other in toward(try mapper(sourceReturning(value)))
        }
        made.remaking = remaking.map { (held: Owning<Source, Item>) in
            held.adapted { (owning: Owning<Source, Item>) in
                { (value: OtherSource) throws(Panic) -> Other in toward(try owning.call(sourceReturning(value))) }
            }
        }
        if let tracked = trackedMapper {
            made.trackedMapper = { (value: OtherSource, location: Location) throws(Panic) -> Other in
                toward(try tracked(sourceReturning(value), location))
            }
        }
        made.located = located.map { (held: Owning<Source, Location, Location, Item>) in
            held.adapted { (owning: Owning<Source, Location, Location, Item>) in
                { (value: OtherSource, caller: Location, traitCaller: Location) throws(Panic) -> Other in
                    toward(try owning.call(sourceReturning(value), caller, traitCaller))
                }
            }
        }
        crossedDrops(made, returning)
        return made
    }
}

extension FilterMapIter {
    public func crossed<OtherSource, Other>(
        _ sourceToward: @escaping (Source) -> OtherSource, _ sourceReturning: @escaping (OtherSource) -> Source,
        _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) -> FilterMapIter<OtherSource, Other> {
        let mapper = self.mapper
        let made = FilterMapIter<OtherSource, Other>(source.crossedItems(sourceToward, sourceReturning)) {
            (value: OtherSource) throws(Panic) -> Other? in try mapper(sourceReturning(value)).map(toward)
        }
        made.remaking = remaking.map { (held: Owning<Source, Item?>) in
            held.adapted { (owning: Owning<Source, Item?>) in
                { (value: OtherSource) throws(Panic) -> Other? in try owning.call(sourceReturning(value)).map(toward) }
            }
        }
        made.located = crossedFilterMapLocated(located, sourceReturning, toward)
        crossedDrops(made, returning)
        return made
    }
}

/// `predicate`, which judges an item of this side, handed one of the other crossed back.
func crossedPredicate<Item, Other, Given>(
    _ predicate: @escaping (Item) throws(Panic) -> Given, _ returning: @escaping (Other) -> Item
) -> (Other) throws(Panic) -> Given {
    { (value: Other) throws(Panic) -> Given in try predicate(returning(value)) }
}

/// What remakes `remaking`, a closure an adapter calls with an item, as one handed an item of the
/// other side crossed back.
func crossedRemaking<Item, Other, Given>(
    _ remaking: Owning<Item, Given>?, _ returning: @escaping (Other) -> Item
) -> Owning<Other, Given>? {
    remaking.map { (held: Owning<Item, Given>) in
        held.adapted { (owning: Owning<Item, Given>) in
            { (value: Other) throws(Panic) -> Given in try owning.call(returning(value)) }
        }
    }
}

/// `located`, a filter-map closure that tracks its caller, handed a source item of the other side
/// crossed back, its item crossed `toward` the other side.
func crossedFilterMapLocated<Source, Item, OtherSource, Other>(
    _ located: ((Source, Location, Location) throws(Panic) -> Item?)?,
    _ sourceReturning: @escaping (OtherSource) -> Source, _ toward: @escaping (Item) -> Other
) -> ((OtherSource, Location, Location) throws(Panic) -> Other?)? {
    guard let located else { return nil }
    return { (value: OtherSource, caller: Location, traitCaller: Location) throws(Panic) -> Other? in
        guard let item = try located(sourceReturning(value), caller, traitCaller) else { return nil }
        return toward(item)
    }
}

/// `located`, a closure that tracks its caller and is handed an item, handed one of the other side
/// crossed back. Unwrapped by `guard`: Swift 6.4's SILGen crashes on `Optional.map` of an escaping
/// closure that throws a typed error into another closure.
func crossedLocated<Item, Other, Given>(
    _ located: ((Item, Location, Location) throws(Panic) -> Given)?, _ returning: @escaping (Other) -> Item
) -> ((Other, Location, Location) throws(Panic) -> Given)? {
    guard let located else { return nil }
    return { (value: Other, caller: Location, traitCaller: Location) throws(Panic) -> Given in
        try located(returning(value), caller, traitCaller)
    }
}

extension FilterIter {
    public func crossed<Other>(_ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item) -> FilterIter<Other> {
        let made = FilterIter<Other>(source.crossedItems(toward, returning), crossedPredicate(predicate, returning))
        made.remaking = crossedRemaking(remaking, returning)
        made.located = crossedLocated(located, returning)
        crossedDrops(made, returning)
        return made
    }
}

extension TakeWhileIter {
    public func crossed<Other>(
        _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) -> TakeWhileIter<Other> {
        let made = TakeWhileIter<Other>(source.crossedItems(toward, returning), crossedPredicate(predicate, returning))
        made.remaking = crossedRemaking(remaking, returning)
        made.located = crossedLocated(located, returning)
        made.finished = finished
        crossedDrops(made, returning)
        return made
    }
}

extension SkipWhileIter {
    public func crossed<Other>(
        _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) -> SkipWhileIter<Other> {
        let made = SkipWhileIter<Other>(source.crossedItems(toward, returning), crossedPredicate(predicate, returning))
        made.remaking = crossedRemaking(remaking, returning)
        made.located = crossedLocated(located, returning)
        made.skipped = skipped
        crossedDrops(made, returning)
        return made
    }
}

extension InspectIter {
    public func crossed<Other>(
        _ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item
    ) -> InspectIter<Other> {
        let made = InspectIter<Other>(source.crossedItems(toward, returning), crossedPredicate(inspector, returning))
        made.remaking = crossedRemaking(remaking, returning)
        made.located = crossedLocated(located, returning)
        crossedDrops(made, returning)
        return made
    }
}

extension ClonedIter {
    /// What it clones crossed, each clone made of an item crossed back and crossed again.
    public func crossed<Other>(_ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item) -> ClonedIter<Other> {
        let map = mapped
        let made = ClonedIter<Other>(
            MapIter<Other, Other>(map.source.crossedItems(toward, returning)) {
                (value: Other, location: Location) throws(Panic) -> Other in
                toward(try map.mapped(returning(value), at: location))
            })
        crossedDrops(made, returning)
        return made
    }
}

extension CopiedIter {
    public func crossed<Other>(_ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item) -> CopiedIter<Other> {
        let made = CopiedIter<Other>(source.crossedItems(toward, returning))
        crossedDrops(made, returning)
        return made
    }
}

extension Repeat {
    /// Its value crossed, each clone made of it crossed back and crossed again.
    public func crossed<Other>(_ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item) -> Repeat<Other> {
        let clone = self.clone
        let made = Repeat<Other>(
            toward(value),
            { (value: Other) throws(Panic) -> Other in toward(try clone(returning(value))) },
            reached: {
                switch reached {
                case .directly: .directly
                case .copied: .copied
                }
            }())
        crossedDrops(made, returning)
        return made
    }
}

extension RepeatN {
    public func crossed<Other>(_ toward: @escaping (Item) -> Other, _ returning: @escaping (Other) -> Item) -> RepeatN<Other> {
        let clone = self.clone
        let made = RepeatN<Other>(
            holding: value.map(toward), remaining: remaining,
            clone: { (value: Other) throws(Panic) -> Other in toward(try clone(returning(value))) })
        crossedDrops(made, returning)
        return made
    }
}

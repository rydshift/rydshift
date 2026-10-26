// The methods of `Iterator` that make an adapter of it.

extension Iter {
    public func map<Mapped>(_ mapper: @escaping (Item) throws(Panic) -> Mapped) -> MapIter<Item, Mapped> {
        MapIter(self, mapper)
    }

    public func filter(_ predicate: @escaping (Item) throws(Panic) -> Swift.Bool) -> FilterIter<Item> {
        FilterIter(self, predicate)
    }

    public func filterMap<Mapped>(_ mapper: @escaping (Item) throws(Panic) -> Mapped?)
        -> FilterMapIter<Item, Mapped>
    {
        FilterMapIter(self, mapper)
    }

    public func mapWhile<Mapped>(_ mapper: @escaping (Item) throws(Panic) -> Mapped?)
        -> MapWhileIter<Item, Mapped>
    {
        MapWhileIter(self, mapper)
    }

    /// `scan`: the closure is handed the state, which it may change, and each item.
    public func scan<State, Mapped>(
        _ state: State, _ step: @escaping (MutRef<State>, Item) throws(Panic) -> Mapped?
    ) -> MapWhileIter<Item, Mapped> {
        var held = state
        let place = MutRef(get: { held }, set: { written in held = written })
        return MapWhileIter(self) { (item: Item) throws(Panic) in try step(place, item) }
    }

    public func enumerate() -> EnumerateIter<Item> {
        EnumerateIter(self)
    }

    public func zip<Other>(_ other: Iter<Other>) -> ZipIter<Item, Other> {
        ZipIter(self, other)
    }

    public func chain(_ other: Iter<Item>) -> ChainIter<Item> {
        ChainIter(self, other)
    }

    public func take(_ count: Swift.UInt) -> TakeIter<Item> {
        TakeIter(self, count)
    }

    public func skip(_ count: Swift.UInt) -> SkipIter<Item> {
        SkipIter(self, count)
    }

    public func takeWhile(_ predicate: @escaping (Item) throws(Panic) -> Swift.Bool) -> TakeWhileIter<Item> {
        TakeWhileIter(self, predicate)
    }

    public func skipWhile(_ predicate: @escaping (Item) throws(Panic) -> Swift.Bool) -> SkipWhileIter<Item> {
        SkipWhileIter(self, predicate)
    }

    public func stepBy(_ step: Swift.UInt) throws(Panic) -> StepByIter<Item> {
        try StepByIter(self, step)
    }

    public func rev() -> RevIter<Item> {
        RevIter(self)
    }

    public func inspect(_ inspector: @escaping (Item) throws(Panic) -> Void) -> InspectIter<Item> {
        InspectIter(self, inspector)
    }

    public func fuse() -> FuseIter<Item> {
        FuseIter(self)
    }

    public func peekable() -> Peekable<Item> {
        Peekable(self)
    }

    /// `flatten`, each item made an iterator by `into`; `fixed` is how many every item holds,
    /// where each is an array of one length.
    public func flatten<Inner>(_ into: @escaping (Item) throws(Panic) -> Iter<Inner>, fixed: Swift.UInt?)
        -> FlattenIter<Item, Inner>
    {
        FlattenIter(self, into, fixed: fixed)
    }

    /// `flat_map`: `flatten` of the closure mapped over the iterator, as Rust's is.
    public func flatMap<Mapped, Inner>(
        _ mapper: @escaping (Item) throws(Panic) -> Mapped,
        _ into: @escaping (Mapped) throws(Panic) -> Iter<Inner>,
        fixed: Swift.UInt?
    ) -> FlattenIter<Mapped, Inner> {
        FlattenIter(MapIter(self, mapper), into, fixed: fixed)
    }

    /// `cloned`, by `Cloning`.
    public func cloned<Cloning: CloneWitness>(_ cloning: Cloning.Type) -> MapIter<Item, Item>
    where Cloning.Value == Item {
        MapIter(self) { (value: Item) throws(Panic) in try Cloning.clone(value) }
    }

    /// `copied`: a copy of a value Swift holds is the value, so the iterator is its own.
    public func copied() -> Iter<Item> {
        self
    }
}

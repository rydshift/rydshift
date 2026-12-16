// The methods of `Iterator` that make an adapter of it.

extension Iter {
    public func map<Mapped>(_ mapper: @escaping (Item) throws(Panic) -> Mapped) -> MapIter<Item, Mapped> {
        MapIter(self, mapper)
    }

    public func map<Mapped>(_ mapper: Owning<Item, Mapped>) -> MapIter<Item, Mapped> {
        MapIter(self, mapper)
    }

    /// `map` by a function that takes where it is called, and the line of the `Fn` trait's method.
    public func map<Mapped>(
        located mapper: @escaping (Item, Location, Location) throws(Panic) -> Mapped
    ) -> MapIter<Item, Mapped> {
        MapIter(self, located: Owning(mapper, drop: nil))
    }

    public func map<Mapped>(located mapper: Owning<Item, Location, Location, Mapped>) -> MapIter<Item, Mapped> {
        MapIter(self, located: mapper)
    }

    public func filter(_ predicate: @escaping (Item) throws(Panic) -> Swift.Bool) -> FilterIter<Item> {
        FilterIter(self, predicate)
    }

    public func filter(_ predicate: Owning<Item, Swift.Bool>) -> FilterIter<Item> {
        FilterIter(self, predicate)
    }

    /// `filter` by a closure that tracks its caller, handed where each method calls it.
    public func filter(_ predicate: @escaping (Item, Location, Location) throws(Panic) -> Swift.Bool) -> FilterIter<Item> {
        FilterIter(self, located: predicate)
    }

    public func filterMap<Mapped>(_ mapper: @escaping (Item) throws(Panic) -> Mapped?)
        -> FilterMapIter<Item, Mapped>
    {
        FilterMapIter(self, mapper)
    }

    public func filterMap<Mapped>(_ mapper: Owning<Item, Mapped?>) -> FilterMapIter<Item, Mapped> {
        FilterMapIter(self, mapper)
    }

    public func filterMap<Mapped>(_ mapper: @escaping (Item, Location, Location) throws(Panic) -> Mapped?)
        -> FilterMapIter<Item, Mapped>
    {
        FilterMapIter(self, located: mapper)
    }

    public func mapWhile<Mapped>(_ mapper: @escaping (Item) throws(Panic) -> Mapped?)
        -> MapWhileIter<Item, Mapped>
    {
        MapWhileIter(self, mapper)
    }

    public func mapWhile<Mapped>(_ mapper: Owning<Item, Mapped?>) -> MapWhileIter<Item, Mapped> {
        MapWhileIter(self, mapper)
    }

    public func mapWhile<Mapped>(_ mapper: @escaping (Item, Location, Location) throws(Panic) -> Mapped?)
        -> MapWhileIter<Item, Mapped>
    {
        MapWhileIter(self, located: mapper)
    }

    /// `scan`: the closure is handed the state, which it may change, and each item.
    public func scan<State, Mapped>(
        _ state: State, _ step: @escaping (MutRef<State>, Item) throws(Panic) -> Mapped?,
        _ dropState: ((State) throws(Panic) -> Void)? = nil
    ) -> ScanIter<Item, State, Mapped> {
        ScanIter(self, state, step, dropState)
    }

    public func scan<State, Mapped>(
        _ state: State, _ step: Owning<MutRef<State>, Item, Mapped?>,
        _ dropState: ((State) throws(Panic) -> Void)? = nil
    ) -> ScanIter<Item, State, Mapped> {
        ScanIter(self, state, step, dropState)
    }

    public func scan<State, Mapped>(
        _ state: State, _ step: @escaping (MutRef<State>, Item, Location, Location) throws(Panic) -> Mapped?,
        _ dropState: ((State) throws(Panic) -> Void)? = nil
    ) -> ScanIter<Item, State, Mapped> {
        ScanIter(self, state, located: step, dropState)
    }

    public func scanObject<State: AnyObject, Mapped>(
        _ state: State, _ step: @escaping (State, Item, Location, Location) throws(Panic) -> Mapped?,
        _ dropState: ((State) throws(Panic) -> Void)? = nil
    ) -> ScanIter<Item, State, Mapped> {
        ScanIter(self, state, located: { (place: MutRef<State>, item: Item, caller: Location, traitCaller: Location) throws(Panic) in
            try step(place.value, item, caller, traitCaller)
        }, dropState)
    }

    /// A scan whose state is a runtime object: its mutable borrow is the object itself.
    public func scanObject<State: AnyObject, Mapped>(
        _ state: State, _ step: @escaping (State, Item) throws(Panic) -> Mapped?,
        _ dropState: ((State) throws(Panic) -> Void)? = nil
    ) -> ScanIter<Item, State, Mapped> {
        ScanIter(self, state, { (place: MutRef<State>, item: Item) throws(Panic) in
            try step(place.value, item)
        }, dropState)
    }

    public func scanObject<State: AnyObject, Mapped>(
        _ state: State, _ step: Owning<State, Item, Mapped?>,
        _ dropState: ((State) throws(Panic) -> Void)? = nil
    ) -> ScanIter<Item, State, Mapped> {
        ScanIter(self, state, { (place: MutRef<State>, item: Item) throws(Panic) in
            try step.call(place.value, item)
        }, dropState).holding(step)
    }

    public func enumerate() -> EnumerateIter<Item> {
        EnumerateIter(self)
    }

    public func zip<Other>(_ other: Iter<Other>) throws(Panic) -> ZipIter<Item, Other> {
        try ZipIter(self, other)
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

    public func takeWhile(_ predicate: Owning<Item, Swift.Bool>) -> TakeWhileIter<Item> {
        TakeWhileIter(self, predicate)
    }

    public func takeWhile(_ predicate: @escaping (Item, Location, Location) throws(Panic) -> Swift.Bool) -> TakeWhileIter<Item> {
        TakeWhileIter(self, located: predicate)
    }

    public func skipWhile(_ predicate: @escaping (Item) throws(Panic) -> Swift.Bool) -> SkipWhileIter<Item> {
        SkipWhileIter(self, predicate)
    }

    public func skipWhile(_ predicate: Owning<Item, Swift.Bool>) -> SkipWhileIter<Item> {
        SkipWhileIter(self, predicate)
    }

    public func skipWhile(_ predicate: @escaping (Item, Location, Location) throws(Panic) -> Swift.Bool) -> SkipWhileIter<Item> {
        SkipWhileIter(self, located: predicate)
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

    public func inspect(_ inspector: Owning<Item, Void>) -> InspectIter<Item> {
        InspectIter(self, inspector)
    }

    public func inspect(_ inspector: @escaping (Item, Location, Location) throws(Panic) -> Void) -> InspectIter<Item> {
        InspectIter(self, located: inspector)
    }

    public func fuse() -> FuseIter<Item> {
        FuseIter(self, keeps: false)
    }

    /// `fuse` of a `FusedIterator`, which is kept and asked again once it ends.
    public func fuseFused() -> FuseIter<Item> {
        FuseIter(self, keeps: true)
    }

    public func peekable() -> Peekable<Item> {
        Peekable(self)
    }

    /// `flatten`, each item made an iterator by `into`, holding as many as `holds` says; `keeps`
    /// where the iterator is a `FusedIterator`, which the flattening's fuse keeps once it ends.
    public func flatten<Inner>(
        _ into: @escaping (Item) throws(Panic) -> Iter<Inner>, _ holds: Holds, keeps: Swift.Bool
    ) -> FlattenIter<Item, Inner> {
        FlattenIter(self, into, holds, keeps: keeps)
    }

    /// `flat_map`: `flatten` of the closure mapped over the iterator, as Rust's is.
    public func flatMap<Mapped, Inner>(
        _ mapper: @escaping (Item) throws(Panic) -> Mapped,
        _ into: @escaping (Mapped) throws(Panic) -> Iter<Inner>,
        _ holds: Holds,
        keeps: Swift.Bool
    ) -> FlattenIter<Mapped, Inner> {
        FlattenIter(MapIter(self, mapper), into, holds, keeps: keeps)
    }

    public func flatMap<Mapped, Inner>(
        _ mapper: Owning<Item, Mapped>,
        _ into: @escaping (Mapped) throws(Panic) -> Iter<Inner>,
        _ holds: Holds,
        keeps: Swift.Bool
    ) -> FlattenIter<Mapped, Inner> {
        FlattenIter(MapIter(self, mapper), into, holds, keeps: keeps)
    }

    /// `flat_map` by a closure that tracks its caller, which the map it flattens calls.
    public func flatMap<Mapped, Inner>(
        _ mapper: @escaping (Item, Location, Location) throws(Panic) -> Mapped,
        _ into: @escaping (Mapped) throws(Panic) -> Iter<Inner>,
        _ holds: Holds,
        keeps: Swift.Bool
    ) -> FlattenIter<Mapped, Inner> {
        FlattenIter(MapIter(self, located: Owning(mapper, drop: nil)), into, holds, keeps: keeps)
    }

    /// `by_ref`, and an iterator a method that takes it by value is handed through a `&mut`.
    public func byRef() -> ByRef<Item> {
        ByRef(self)
    }

    /// `cloned`, by `Cloning`.
    public func cloned<Cloning: CloneWitness>(_ cloning: Cloning.Type) -> ClonedIter<Item>
    where Cloning.Value == Item {
        ClonedIter(MapIter(self, tracked: { (value: Item, location: Location) throws(Panic) in
            try Cloning.clone(value, at: location)
        }))
    }
}

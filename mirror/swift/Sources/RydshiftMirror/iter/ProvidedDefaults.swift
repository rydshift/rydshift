// What a provided method's default makes of the call where it reaches an impl's own of another
// one (`Provided.swift`), each in the shape of the requirement of the method the call is of: the
// comparison `eq`, `partial_cmp`, `cmp` and `is_sorted` hand the method that takes one, and the
// closure `max_by_key`, `min_by_key` and `is_sorted_by_key` hand `map`.

extension IteratorProvidedWitness {
    /// `eq`, and `ne` before it negates it, as `eq_by` of `==`.
    public static func eqByEq<
        Iterable, Witness1: IntoIteratorWitness, Witness2: PartialEqWitness, DropI: DropGlue, DropIntoIter1: DropGlue,
        DropItem1: DropGlue
    >(
        _ param0: Value, _ param1: Iterable, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ dropI: DropI.Type,
        _ dropIntoIter1: DropIntoIter1.Type, _ dropItem1: DropItem1.Type, _ caller: Location
    ) throws(Panic) -> Swift.Bool
    where
        Witness1.Value == Iterable, Witness2.Value == Item, Witness2.Other == Witness1.Item, DropI.Value == Iterable,
        DropIntoIter1.Value == Witness1.IntoIter, DropItem1.Value == Witness1.Item
    {
        let compared = Owning<Item, Witness1.Item, Location, Location, Swift.Bool>(
            { (left: Item, right: Witness1.Item, at: Location, _: Location) throws(Panic) -> Swift.Bool in
                try Witness2.eq(left, right, at: at)
            }, drop: nil)
        return try eqBy(param0, param1, compared, witness1, dropI, dropIntoIter1, dropItem1, caller)
    }

    /// `partial_cmp`, and `lt` and its kin before they read the ordering, as `partial_cmp_by` of
    /// `partial_cmp`.
    public static func partialCmpByPartialCmp<
        Iterable, Witness1: IntoIteratorWitness, Witness2: PartialOrdWitness, Witness3: PartialEqWitness, DropI: DropGlue,
        DropIntoIter1: DropGlue, DropItem1: DropGlue
    >(
        _ param0: Value, _ param1: Iterable, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ witness3: Witness3.Type,
        _ dropI: DropI.Type, _ dropIntoIter1: DropIntoIter1.Type, _ dropItem1: DropItem1.Type, _ caller: Location
    ) throws(Panic) -> Ordering?
    where
        Witness1.Value == Iterable, Witness2.Value == Item, Witness2.Other == Witness1.Item, Witness3.Value == Item,
        Witness3.Other == Witness1.Item, DropI.Value == Iterable, DropIntoIter1.Value == Witness1.IntoIter,
        DropItem1.Value == Witness1.Item
    {
        let compared = Owning<Item, Witness1.Item, Location, Location, Ordering?>(
            { (left: Item, right: Witness1.Item, at: Location, _: Location) throws(Panic) -> Ordering? in
                try Witness2.partialCmp(left, right, at: at)
            }, drop: nil)
        return try partialCmpBy(param0, param1, compared, witness1, dropI, dropIntoIter1, dropItem1, caller)
    }

    /// `cmp`, as `cmp_by` of `cmp`, handed the glue of its items, which `cmp_by` takes of what it
    /// compares them to and `cmp` pins to them.
    public static func cmpByCmp<
        Iterable, Witness1: IntoIteratorWitness, Witness2: OrdWitness, Witness3: PartialOrdWitness,
        Witness4: PartialEqWitness, DropI: DropGlue, DropIntoIter1: DropGlue, DropItem: DropGlue
    >(
        _ param0: Value, _ param1: Iterable, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ witness3: Witness3.Type,
        _ witness4: Witness4.Type, _ dropI: DropI.Type, _ dropIntoIter1: DropIntoIter1.Type,
        _ dropItem: DropItem.Type, _ caller: Location
    ) throws(Panic) -> Ordering
    where
        Witness1.Value == Iterable, Witness1.Item == Item, Witness2.Value == Item, Witness3.Value == Item,
        Witness3.Other == Item, Witness4.Value == Item, Witness4.Other == Item, DropI.Value == Iterable,
        DropIntoIter1.Value == Witness1.IntoIter, DropItem.Value == Item
    {
        let compared = Owning<Item, Witness1.Item, Location, Location, Ordering>(
            { (left: Item, right: Witness1.Item, _: Location, _: Location) throws(Panic) -> Ordering in
                try Witness2.cmp(left, right)
            }, drop: nil)
        return try cmpBy(param0, param1, compared, witness1, dropI, dropIntoIter1, dropItem, caller)
    }

    /// `is_sorted`, as `is_sorted_by` of `<=`.
    public static func isSortedByLe<Witness2: PartialOrdWitness, Witness3: PartialEqWitness>(
        _ param0: Value, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ caller: Location
    ) throws(Panic) -> Swift.Bool
    where Witness2.Value == Item, Witness2.Other == Item, Witness3.Value == Item, Witness3.Other == Item {
        let compared = Owning<Item, Item, Location, Location, Swift.Bool>(
            { (left: Item, right: Item, at: Location, _: Location) throws(Panic) -> Swift.Bool in
                try Witness2.le(left, right, at: at)
            }, drop: nil)
        return try isSortedBy(param0, compared, caller)
    }

    /// `max_by_key` and `min_by_key`, as `map` of `|x| (f(&x), x)`, which owns `f`, handed the
    /// glue of what it maps to. No impl's own `map` gives back a `Map`, which only the standard
    /// library builds, so it never returns.
    public static func mapKeyed<
        Mapped, Witness2: OrdWitness, Witness3: PartialOrdWitness, Witness4: PartialEqWitness, DropB: DropGlue,
        DropKeyed: DropGlue
    >(
        _ param0: Value, _ param1: Owning<Item, Location, Location, Mapped>, _ witness2: Witness2.Type,
        _ witness3: Witness3.Type, _ witness4: Witness4.Type, _ dropB: DropB.Type, _ dropKeyed: DropKeyed.Type,
        _ caller: Location
    ) throws(Panic) -> Never
    where
        Witness2.Value == Mapped, Witness3.Value == Mapped, Witness3.Other == Mapped, Witness4.Value == Mapped, Witness4.Other == Mapped,
        DropB.Value == Mapped, DropKeyed.Value == (Mapped, Item)
    {
        let keyed = Owning<Item, Location, Location, (Mapped, Item)>(
            { (item: Item, at: Location, definition: Location) throws(Panic) -> (Mapped, Item) in
                (try param1.call(item, at, definition), item)
            }, drop: { () throws(Panic) in try param1.drop() })
        _ = try map(param0, keyed, dropKeyed, caller)
        fatalError("an impl's own map gave back a Map")
    }

    /// `is_sorted_by_key`, as `map` of its closure. No impl's own `map` gives back a `Map`, so it
    /// never returns.
    public static func mapItself<Key, Witness4: PartialOrdWitness, Witness5: PartialEqWitness, DropK: DropGlue>(
        _ param0: Value, _ param1: Owning<Item, Location, Location, Key>, _ witness4: Witness4.Type,
        _ witness5: Witness5.Type, _ dropK: DropK.Type, _ caller: Location
    ) throws(Panic) -> Never
    where Witness4.Value == Key, Witness4.Other == Key, Witness5.Value == Key, Witness5.Other == Key, DropK.Value == Key {
        _ = try map(param0, param1, dropK, caller)
        fatalError("an impl's own map gave back a Map")
    }
}

// The iterator traits of a value of the program's that a function generic code holds was made
// of, and what extends it or makes an iterator of it: each the value's own impl, stepping the
// place the holder holds it in (`ProgramHolder.swift`).

/// The `Iterator` of the program's value a function generic code holds was made of.
public struct ProgramIterator<Own: IteratorWitness, Held: ProgramHolder>: IteratorWitness {
    public typealias Value = Held
    public typealias Item = Own.Item

    public static func next(_ iterator: MutRef<Held>) throws(Panic) -> Item? {
        try Own.next(iterator.value.programPlace(Own.Value.self))
    }

    public static func sizeHint(_ iterator: Held) throws(Panic) -> SizeHint {
        try Own.sizeHint(iterator.programValue(Own.Value.self))
    }

    public static func nth(_ iterator: MutRef<Held>, _ index: Swift.UInt) throws(Panic) -> Item? {
        try Own.nth(iterator.value.programPlace(Own.Value.self), index)
    }

    public static func count(_ iterator: Held) throws(Panic) -> Swift.UInt {
        try Own.count(iterator.programValue(Own.Value.self))
    }

    public static func last(_ iterator: Held) throws(Panic) -> Item? {
        try Own.last(iterator.programValue(Own.Value.self))
    }

    public static func count(_ iterator: Held, at location: Location) throws(Panic) -> Swift.UInt {
        try Own.count(iterator.programValue(Own.Value.self), at: location)
    }

    public static func last(_ iterator: Held, at location: Location) throws(Panic) -> Item? {
        try Own.last(iterator.programValue(Own.Value.self), at: location)
    }

    public static func fold<Accumulated>(_ iterator: Held, _ initial: Accumulated, _ folder: Owning<Accumulated, Item, Accumulated>) throws(Panic) -> Accumulated {
        try Own.fold(iterator.programValue(Own.Value.self), initial, folder)
    }

    public static func tryFold<Accumulated, Stop>(_ iterator: MutRef<Held>, _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>) throws(Panic) -> Flow<Accumulated, Stop> {
        try Own.tryFold(iterator.value.programPlace(Own.Value.self), initial, folder)
    }

    public static func fold<Accumulated>(_ iterator: Held, _ initial: Accumulated, _ folder: Owning<Accumulated, Item, Accumulated>, at location: Location) throws(Panic) -> Accumulated {
        try Own.fold(iterator.programValue(Own.Value.self), initial, folder, at: location)
    }

    public static func tryFold<Accumulated, Stop>(_ iterator: MutRef<Held>, _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>, at location: Location) throws(Panic) -> Flow<Accumulated, Stop> {
        try Own.tryFold(iterator.value.programPlace(Own.Value.self), initial, folder, at: location)
    }

    public static func forEach(_ iterator: Held, _ visitor: Owning<Item, Void>) throws(Panic) {
        try Own.forEach(iterator.programValue(Own.Value.self), visitor)
    }

    public static func tryForEach<Stop>(_ iterator: MutRef<Held>, _ visitor: (Item) throws(Panic) -> Flow<Void, Stop>) throws(Panic) -> Flow<Void, Stop> {
        try Own.tryForEach(iterator.value.programPlace(Own.Value.self), visitor)
    }

    public static func tryFind<Stop>(_ iterator: MutRef<Held>, _ predicate: (Item) throws(Panic) -> Flow<Swift.Bool, Stop>) throws(Panic) -> Flow<Item?, Stop> {
        try Own.tryFind(iterator.value.programPlace(Own.Value.self), predicate)
    }

    public static func tryReduce<Stop>(_ iterator: MutRef<Held>, _ reducer: (Item, Item) throws(Panic) -> Flow<Item, Stop>) throws(Panic) -> Flow<Item?, Stop> {
        try Own.tryReduce(iterator.value.programPlace(Own.Value.self), reducer)
    }

    public static func any(_ iterator: MutRef<Held>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        try Own.any(iterator.value.programPlace(Own.Value.self), predicate)
    }

    public static func all(_ iterator: MutRef<Held>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        try Own.all(iterator.value.programPlace(Own.Value.self), predicate)
    }

    public static func find(_ iterator: MutRef<Held>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Item? {
        try Own.find(iterator.value.programPlace(Own.Value.self), predicate)
    }

    public static func position(_ iterator: MutRef<Held>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.UInt? {
        try Own.position(iterator.value.programPlace(Own.Value.self), predicate)
    }

    public static func findMap<Mapped>(_ iterator: MutRef<Held>, _ mapper: (Item) throws(Panic) -> Mapped?) throws(Panic) -> Mapped? {
        try Own.findMap(iterator.value.programPlace(Own.Value.self), mapper)
    }

    public static func reduce(_ iterator: Held, _ reducer: (Item, Item) throws(Panic) -> Item) throws(Panic) -> Item? {
        try Own.reduce(iterator.programValue(Own.Value.self), reducer)
    }

    public static func next(_ iterator: MutRef<Held>, at location: Location) throws(Panic) -> Item? {
        try Own.next(iterator.value.programPlace(Own.Value.self), at: location)
    }

    public static func nth(_ iterator: MutRef<Held>, _ index: Swift.UInt, at location: Location) throws(Panic) -> Item? {
        try Own.nth(iterator.value.programPlace(Own.Value.self), index, at: location)
    }

    public static func findMap<Mapped>(_ iterator: MutRef<Held>, _ mapper: (Item) throws(Panic) -> Mapped?, at location: Location) throws(Panic) -> Mapped? {
        try Own.findMap(iterator.value.programPlace(Own.Value.self), mapper, at: location)
    }

    public static func sizeHint(_ iterator: Held, at location: Location) throws(Panic) -> SizeHint {
        try Own.sizeHint(iterator.programValue(Own.Value.self), at: location)
    }

    public static func forEach(_ iterator: Held, _ visitor: Owning<Item, Void>, at location: Location) throws(Panic) {
        try Own.forEach(iterator.programValue(Own.Value.self), visitor, at: location)
    }

    public static func any(_ iterator: MutRef<Held>, _ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool {
        try Own.any(iterator.value.programPlace(Own.Value.self), predicate, at: location)
    }

    public static func find(_ iterator: MutRef<Held>, _ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Item? {
        try Own.find(iterator.value.programPlace(Own.Value.self), predicate, at: location)
    }

    public static func all(_ iterator: MutRef<Held>, _ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool {
        try Own.all(iterator.value.programPlace(Own.Value.self), predicate, at: location)
    }

    public static func reduce(_ iterator: Held, _ reducer: (Item, Item) throws(Panic) -> Item, at location: Location) throws(Panic) -> Item? {
        try Own.reduce(iterator.programValue(Own.Value.self), reducer, at: location)
    }

    public static func maxBy(_ iterator: Held, _ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic) -> Item? {
        try Own.maxBy(iterator.programValue(Own.Value.self), compare)
    }

    public static func minBy(_ iterator: Held, _ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic) -> Item? {
        try Own.minBy(iterator.programValue(Own.Value.self), compare)
    }

    public static func _dropValue(_ iterator: Held) throws(Panic) {
        try Own._dropValue(iterator.programValue(Own.Value.self))
    }
}

/// The `DoubleEndedIterator` of the program's value a function generic code holds was made of.
public struct ProgramDoubleEndedIterator<Own: DoubleEndedIteratorWitness, Held: ProgramHolder>: DoubleEndedIteratorWitness {
    public typealias Value = Held
    public typealias Bound0 = ProgramIterator<Own.Bound0, Held>

    public static func nextBack(_ iterator: MutRef<Held>) throws(Panic) -> Bound0.Item? {
        try Own.nextBack(iterator.value.programPlace(Own.Value.self))
    }

    public static func nthBack(_ iterator: MutRef<Held>, _ index: Swift.UInt) throws(Panic) -> Bound0.Item? {
        try Own.nthBack(iterator.value.programPlace(Own.Value.self), index)
    }

    public static func rfold<Accumulated>(_ iterator: Held, _ initial: Accumulated, _ folder: Owning<Accumulated, Bound0.Item, Accumulated>) throws(Panic) -> Accumulated {
        try Own.rfold(iterator.programValue(Own.Value.self), initial, folder)
    }

    public static func tryRfold<Accumulated, Stop>(_ iterator: MutRef<Held>, _ initial: Accumulated, _ folder: (Accumulated, Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>) throws(Panic) -> Flow<Accumulated, Stop> {
        try Own.tryRfold(iterator.value.programPlace(Own.Value.self), initial, folder)
    }

    public static func tryRfold<Accumulated, Stop>(_ iterator: MutRef<Held>, _ initial: Accumulated, _ folder: (Accumulated, Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>, at location: Location) throws(Panic) -> Flow<Accumulated, Stop> {
        try Own.tryRfold(iterator.value.programPlace(Own.Value.self), initial, folder, at: location)
    }

    public static func nextBack(_ iterator: MutRef<Held>, at location: Location) throws(Panic) -> Bound0.Item? {
        try Own.nextBack(iterator.value.programPlace(Own.Value.self), at: location)
    }

    public static func nthBack(_ iterator: MutRef<Held>, _ index: Swift.UInt, at location: Location) throws(Panic) -> Bound0.Item? {
        try Own.nthBack(iterator.value.programPlace(Own.Value.self), index, at: location)
    }

    public static func rfold<Accumulated>(_ iterator: Held, _ initial: Accumulated, _ folder: Owning<Accumulated, Bound0.Item, Accumulated>, at location: Location) throws(Panic) -> Accumulated {
        try Own.rfold(iterator.programValue(Own.Value.self), initial, folder, at: location)
    }
}

/// The `ExactSizeIterator` of the program's value a function generic code holds was made of.
public struct ProgramExactSizeIterator<Own: ExactSizeIteratorWitness, Held: ProgramHolder>: ExactSizeIteratorWitness {
    public typealias Value = Held
    public typealias Bound0 = ProgramIterator<Own.Bound0, Held>

    public static func len(_ iterator: Held) throws(Panic) -> Swift.UInt {
        try Own.len(iterator.programValue(Own.Value.self))
    }

    public static func len(_ iterator: Held, at location: Location) throws(Panic) -> Swift.UInt {
        try Own.len(iterator.programValue(Own.Value.self), at: location)
    }
}

/// The `Extend` of the program's value a function generic code holds was made of.
public struct ProgramExtend<Own: ExtendWitness, Held: ProgramHolder>: ExtendWitness {
    public typealias Value = Held
    public typealias A = Own.A

    public static func extend<I, Witness0: IntoIteratorWitness>(_ value: MutRef<Held>, _ iterable: I, _ witness0: Witness0.Type) throws(Panic) where Witness0.Value == I, Witness0.Item == A {
        try Own.extend(value.value.programPlace(Own.Value.self), iterable, witness0)
    }

    public static func extendOne(_ value: MutRef<Held>, _ item: A, _ dropItem: ((A) throws(Panic) -> Void)?) throws(Panic) {
        try Own.extendOne(value.value.programPlace(Own.Value.self), item, dropItem)
    }

    public static func extendReserve(_ value: MutRef<Held>, _ additional: Swift.UInt) throws(Panic) {
        try Own.extendReserve(value.value.programPlace(Own.Value.self), additional)
    }
}

/// The `IntoIterator` of the program's value a function generic code holds was made of.
public struct ProgramIntoIterator<Own: IntoIteratorWitness, Held: ProgramHolder>: IntoIteratorWitness {
    public typealias Value = Held
    public typealias Item = Own.Item
    public typealias IntoIter = Own.IntoIter
    public typealias IntoIterBound0 = Own.IntoIterBound0

    public static func intoIter(_ value: Held) throws(Panic) -> IntoIter {
        try Own.intoIter(value.programValue(Own.Value.self))
    }

    public static func _dropIntoIter(_ iterator: IntoIter) throws(Panic) {
        try Own._dropIntoIter(iterator)
    }

    public static func _dropValue(_ iterable: Held) throws(Panic) {
        try Own._dropValue(iterable.programValue(Own.Value.self))
    }
}

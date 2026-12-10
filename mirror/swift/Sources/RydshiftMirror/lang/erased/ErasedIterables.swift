// The iterator traits other than `Iterator` (`ErasedIterators.swift`) of a value of an associated
// type generic over parameters of its own, which generic code holds as `Any`
// (`ErasedAssociated.swift`), and the witnesses that read the impl's iterator as the enum's,
// which a requirement of `Iterator` that asks a witness of the iterator itself is handed: each
// forwards to the impl's, the iterator read back as the impl's type, an item given back as the
// enum's, which is the impl's or the `Any` that holds it where the bound leaves the items open, and
// then the impl's witness is read at it (`RecastItems.swift`, `RecastWitnesses.swift`).

/// `DoubleEndedIterator` of such a value, whose `Bound0` is `ErasedDoubleEndedIteratorIterator`
/// of it.
public protocol ErasedDoubleEndedIterator: DoubleEndedIteratorWitness {
    static var erased: any DoubleEndedIteratorWitness.Type { get }
}

extension ErasedDoubleEndedIterator {
    /// The impl's witness, at the items the enum's impl of `Iterator` gives: where the bound
    /// leaves them open, the impl's read as the `Any` that holds them.
    static var openedBack: any DoubleEndedIteratorWitness.Type {
        func opened<Opened: DoubleEndedIteratorWitness>(_: Opened.Type) -> any DoubleEndedIteratorWitness.Type {
            if Opened.Bound0.Item.self == Bound0.Item.self { return Opened.self }
            return RecastDoubleEndedItems<Opened, RecastItems<Opened.Bound0, Bound0.Item>>.self
        }
        return opened(erased)
    }

    public static func owns(_ method: OwnedProvided) -> Swift.Bool {
        func forwarded<Opened: DoubleEndedIteratorWitness>(_: Opened.Type) -> Swift.Bool {
            Opened.owns(method)
        }
        return forwarded(openedBack)
    }

    public static func advanceBackBy(
        _ param0: MutRef<Value>, _ param1: Swift.UInt, _ caller: Location
    ) throws(Panic) -> RustResult<(), Swift.UInt> {
        func forwarded<Opened: DoubleEndedIteratorWitness>(_: Opened.Type) throws(Panic) -> RustResult<(), Swift.UInt> {
            try Opened.advanceBackBy(param0.recast(Opened.Value.self), param1, caller)
        }
        return try forwarded(openedBack)
    }

    public static func rfind(
        _ param0: MutRef<Value>, _ param1: Owning<Bound0.Item, Location, Location, Swift.Bool>, _ caller: Location
    ) throws(Panic) -> Bound0.Item? {
        func forwarded<Opened: DoubleEndedIteratorWitness>(_: Opened.Type) throws(Panic) -> Bound0.Item? {
            castOrAbort(try Opened.rfind(
                param0.recast(Opened.Value.self),
                same(param1, Owning<Opened.Bound0.Item, Location, Location, Swift.Bool>.self), caller), (Bound0.Item?).self, "Bound0.Item?")
        }
        return try forwarded(openedBack)
    }

    public static func nextBack(_ iterator: MutRef<Value>) throws(Panic) -> Bound0.Item? {
        func forwarded<Opened: DoubleEndedIteratorWitness>(_: Opened.Type) throws(Panic) -> Bound0.Item? {
            castOrAbort(try Opened.nextBack(iterator.recast(Opened.Value.self)), (Bound0.Item?).self, "Bound0.Item?")
        }
        return try forwarded(openedBack)
    }

    public static func nextBack(_ iterator: MutRef<Value>, at location: Location) throws(Panic) -> Bound0.Item? {
        func forwarded<Opened: DoubleEndedIteratorWitness>(_: Opened.Type) throws(Panic) -> Bound0.Item? {
            castOrAbort(try Opened.nextBack(iterator.recast(Opened.Value.self), at: location), (Bound0.Item?).self, "Bound0.Item?")
        }
        return try forwarded(openedBack)
    }

    public static func nthBack(_ iterator: MutRef<Value>, _ index: Swift.UInt) throws(Panic) -> Bound0.Item? {
        func forwarded<Opened: DoubleEndedIteratorWitness>(_: Opened.Type) throws(Panic) -> Bound0.Item? {
            castOrAbort(try Opened.nthBack(iterator.recast(Opened.Value.self), index), (Bound0.Item?).self, "Bound0.Item?")
        }
        return try forwarded(openedBack)
    }

    public static func nthBack(
        _ iterator: MutRef<Value>, _ index: Swift.UInt, at location: Location
    ) throws(Panic) -> Bound0.Item? {
        func forwarded<Opened: DoubleEndedIteratorWitness>(_: Opened.Type) throws(Panic) -> Bound0.Item? {
            castOrAbort(try Opened.nthBack(iterator.recast(Opened.Value.self), index, at: location), (Bound0.Item?).self, "Bound0.Item?")
        }
        return try forwarded(openedBack)
    }

    public static func rfold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Bound0.Item, Accumulated>
    ) throws(Panic) -> Accumulated {
        func forwarded<Opened: DoubleEndedIteratorWitness>(_: Opened.Type) throws(Panic) -> Accumulated {
            try Opened.rfold(
                castOrAbort(iterator, Opened.Value.self, "Opened.Value"), initial,
                same(folder, Owning<Accumulated, Opened.Bound0.Item, Accumulated>.self))
        }
        return try forwarded(openedBack)
    }

    public static func rfold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Bound0.Item, Accumulated>,
        at location: Location
    ) throws(Panic) -> Accumulated {
        func forwarded<Opened: DoubleEndedIteratorWitness>(_: Opened.Type) throws(Panic) -> Accumulated {
            try Opened.rfold(
                castOrAbort(iterator, Opened.Value.self, "Opened.Value"), initial,
                same(folder, Owning<Accumulated, Opened.Bound0.Item, Accumulated>.self), at: location)
        }
        return try forwarded(openedBack)
    }

    public static func tryRfold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        func forwarded<Opened: DoubleEndedIteratorWitness>(_: Opened.Type) throws(Panic) -> Flow<Accumulated, Stop> {
            try Opened.tryRfold(iterator.recast(Opened.Value.self), initial) {
                (accumulated: Accumulated, item: Opened.Bound0.Item) throws(Panic) in
                try folder(accumulated, castOrAbort(item, Bound0.Item.self, "Bound0.Item"))
            }
        }
        return try forwarded(openedBack)
    }

    public static func tryRfold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>, at location: Location
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        func forwarded<Opened: DoubleEndedIteratorWitness>(_: Opened.Type) throws(Panic) -> Flow<Accumulated, Stop> {
            try Opened.tryRfold(
                iterator.recast(Opened.Value.self), initial,
                { (accumulated: Accumulated, item: Opened.Bound0.Item) throws(Panic) in
                    try folder(accumulated, castOrAbort(item, Bound0.Item.self, "Bound0.Item"))
                }, at: location)
        }
        return try forwarded(openedBack)
    }
}

/// `value` as `Same`, the type it is, which Swift knows only once the impl's witness is opened:
/// the items of an erased iterator and of the impl's are the same type.
func same<Value, Same>(_ value: Value, _ type: Same.Type) -> Same {
    castOrAbort(value, Same.self, "Same")
}

/// The `Iterator` of an erased `DoubleEndedIterator`'s impl, of `Item`.
public enum ErasedDoubleEndedIteratorIterator<Source: ErasedDoubleEndedIterator, Item>: ErasedIterator {
    public typealias Value = Source.Value

    public static var erased: any IteratorWitness.Type { erasedIteratorOfBack(Source.erased) }
}

/// The impl of `Iterator` a `DoubleEndedIterator`'s witness names: what an erased iterator of the
/// same value forwards to, which each erased iterator trait of it names as its own.
public func erasedIteratorOfBack<Witness: DoubleEndedIteratorWitness>(_ witness: Witness.Type) -> any IteratorWitness.Type {
    Witness.Bound0.self
}

/// `ExactSizeIterator` of such a value, whose `Bound0` is `ErasedExactSizeIteratorIterator` of
/// it.
public protocol ErasedExactSizeIterator: ExactSizeIteratorWitness {
    static var erased: any ExactSizeIteratorWitness.Type { get }
}

extension ErasedExactSizeIterator {
    public static func owns(_ method: OwnedProvided) -> Swift.Bool {
        func forwarded<Opened: ExactSizeIteratorWitness>(_: Opened.Type) -> Swift.Bool {
            Opened.owns(method)
        }
        return forwarded(erased)
    }

    public static func isEmpty(_ param0: Value, _ caller: Location) throws(Panic) -> Swift.Bool {
        func forwarded<Opened: ExactSizeIteratorWitness>(_: Opened.Type) throws(Panic) -> Swift.Bool {
            try Opened.isEmpty(castOrAbort(param0, Opened.Value.self, "Opened.Value"), caller)
        }
        return try forwarded(erased)
    }

    public static func len(_ iterator: Value) throws(Panic) -> Swift.UInt {
        func forwarded<Opened: ExactSizeIteratorWitness>(_: Opened.Type) throws(Panic) -> Swift.UInt {
            try Opened.len(castOrAbort(iterator, Opened.Value.self, "Opened.Value"))
        }
        return try forwarded(erased)
    }

    public static func len(_ iterator: Value, at location: Location) throws(Panic) -> Swift.UInt {
        func forwarded<Opened: ExactSizeIteratorWitness>(_: Opened.Type) throws(Panic) -> Swift.UInt {
            try Opened.len(castOrAbort(iterator, Opened.Value.self, "Opened.Value"), at: location)
        }
        return try forwarded(erased)
    }
}

/// The `Iterator` of an erased `ExactSizeIterator`'s impl, of `Item`.
public enum ErasedExactSizeIteratorIterator<Source: ErasedExactSizeIterator, Item>: ErasedIterator {
    public typealias Value = Source.Value

    public static var erased: any IteratorWitness.Type { erasedIteratorOfExact(Source.erased) }
}

/// The impl of `Iterator` an `ExactSizeIterator`'s witness names.
public func erasedIteratorOfExact<Witness: ExactSizeIteratorWitness>(_ witness: Witness.Type) -> any IteratorWitness.Type {
    Witness.Bound0.self
}

/// `IntoIterator` of such a value, which makes an iterator generic code holds as `Any` too,
/// stepped by `ErasedIntoIteratorIterator` of it.
public protocol ErasedIntoIterator: IntoIteratorWitness {
    static var erased: any IntoIteratorWitness.Type { get }
}

extension ErasedIntoIterator {
    public static func intoIter(_ value: Value) throws(Panic) -> IntoIter {
        func forwarded<Opened: IntoIteratorWitness>(_: Opened.Type) throws(Panic) -> IntoIter {
            castOrAbort(try Opened.intoIter(castOrAbort(value, Opened.Value.self, "Opened.Value")), IntoIter.self, "IntoIter")
        }
        return try forwarded(erased)
    }

    public static func _dropIntoIter(_ iterator: IntoIter) throws(Panic) {
        func forwarded<Opened: IntoIteratorWitness>(_: Opened.Type) throws(Panic) {
            try Opened._dropIntoIter(castOrAbort(iterator, Opened.IntoIter.self, "Opened.IntoIter"))
        }
        try forwarded(erased)
    }

    public static func _dropValue(_ iterable: Value) throws(Panic) {
        func forwarded<Opened: IntoIteratorWitness>(_: Opened.Type) throws(Panic) {
            try Opened._dropValue(castOrAbort(iterable, Opened.Value.self, "Opened.Value"))
        }
        try forwarded(erased)
    }
}

/// The `Iterator` of what an erased `IntoIterator`'s impl makes.
public enum ErasedIntoIteratorIterator<Source: ErasedIntoIterator>: ErasedIterator {
    public typealias Value = Any
    public typealias Item = Source.Item

    public static var erased: any IteratorWitness.Type { erasedIteratorOfIterable(Source.erased) }
}

func erasedIteratorOfIterable<Witness: IntoIteratorWitness>(_ witness: Witness.Type) -> any IteratorWitness.Type {
    Witness.IntoIterBound0.self
}

/// `Extend<A>` of such a value.
public protocol ErasedExtend: ExtendWitness {
    static var erased: any ExtendWitness.Type { get }
}

extension ErasedExtend {
    /// The impl's witness, of the same items, or of those the `Any` it takes in holds.
    static var openedExtend: any ExtendWitness<Item>.Type {
        if let same = erased as? any ExtendWitness<Item>.Type { return same }
        func recast<Opened: ExtendWitness>(_: Opened.Type) -> any ExtendWitness<Item>.Type {
            RecastExtend<Opened, Item>.self
        }
        return recast(erased)
    }

    public static func extend<Iterable, Witness0: IntoIteratorWitness>(
        _ value: MutRef<Value>, _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) where Witness0.Value == Iterable, Witness0.Item == Item {
        func forwarded<Opened: ExtendWitness<Item>>(_: Opened.Type) throws(Panic) {
            try Opened.extend(value.recast(Opened.Value.self), iterable, witness0, at: location)
        }
        try forwarded(openedExtend)
    }

    public static func extendOne(
        _ value: MutRef<Value>, _ item: Item, _ dropItem: ((Item) throws(Panic) -> Void)?, at location: Location
    ) throws(Panic) {
        func forwarded<Opened: ExtendWitness<Item>>(_: Opened.Type) throws(Panic) {
            try Opened.extendOne(value.recast(Opened.Value.self), item, dropItem, at: location)
        }
        try forwarded(openedExtend)
    }

    public static func extendReserve(_ value: MutRef<Value>, _ additional: Swift.UInt, at location: Location) throws(Panic) {
        func forwarded<Opened: ExtendWitness<Item>>(_: Opened.Type) throws(Panic) {
            try Opened.extendReserve(value.recast(Opened.Value.self), additional, at: location)
        }
        try forwarded(openedExtend)
    }
}

/// `FromIterator<A>` of such a value.
public protocol ErasedFromIterator: FromIteratorWitness {
    static var erased: any FromIteratorWitness.Type { get }
}

extension ErasedFromIterator {
    /// The impl's witness, of the same items, or of those the `Any` it takes in holds.
    static var openedFromIterator: any FromIteratorWitness<Item>.Type {
        if let same = erased as? any FromIteratorWitness<Item>.Type { return same }
        func recast<Opened: FromIteratorWitness>(_: Opened.Type) -> any FromIteratorWitness<Item>.Type {
            RecastFromIterator<Opened, Item>.self
        }
        return recast(erased)
    }

    public static func fromIter<Iterable, Witness0: IntoIteratorWitness>(
        _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) -> Value where Witness0.Value == Iterable, Witness0.Item == Item {
        func forwarded<Opened: FromIteratorWitness<Item>>(_: Opened.Type) throws(Panic) -> Value {
            castOrAbort(try Opened.fromIter(iterable, witness0, at: location), Value.self, "Value")
        }
        return try forwarded(openedFromIterator)
    }
}

/// `Sum<A>` of such a value.
public protocol ErasedSum: SumWitness {
    static var erased: any SumWitness.Type { get }
}

extension ErasedSum {
    /// The impl's witness, of the same items, or of those the `Any` it takes in holds.
    static var openedSum: any SumWitness<Item>.Type {
        if let same = erased as? any SumWitness<Item>.Type { return same }
        func recast<Opened: SumWitness>(_: Opened.Type) -> any SumWitness<Item>.Type {
            RecastSum<Opened, Item>.self
        }
        return recast(erased)
    }

    public static func sum<Iterator, Witness0: IteratorWitness>(
        _ iterator: Iterator, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) -> Value where Witness0.Value == Iterator, Witness0.Item == Item {
        func forwarded<Opened: SumWitness<Item>>(_: Opened.Type) throws(Panic) -> Value {
            castOrAbort(try Opened.sum(iterator, witness0, at: location), Value.self, "Value")
        }
        return try forwarded(openedSum)
    }
}

/// `Product<A>` of such a value.
public protocol ErasedProduct: ProductWitness {
    static var erased: any ProductWitness.Type { get }
}

extension ErasedProduct {
    /// The impl's witness, of the same items, or of those the `Any` it takes in holds.
    static var openedProduct: any ProductWitness<Item>.Type {
        if let same = erased as? any ProductWitness<Item>.Type { return same }
        func recast<Opened: ProductWitness>(_: Opened.Type) -> any ProductWitness<Item>.Type {
            RecastProduct<Opened, Item>.self
        }
        return recast(erased)
    }

    public static func product<Iterator, Witness0: IteratorWitness>(
        _ iterator: Iterator, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) -> Value where Witness0.Value == Iterator, Witness0.Item == Item {
        func forwarded<Opened: ProductWitness<Item>>(_: Opened.Type) throws(Panic) -> Value {
            castOrAbort(try Opened.product(iterator, witness0, at: location), Value.self, "Value")
        }
        return try forwarded(openedProduct)
    }
}

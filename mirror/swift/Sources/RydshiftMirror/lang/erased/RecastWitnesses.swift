// The witnesses an iterator whose items generic code holds as another type than the impl's
// (`RecastItems.swift`) hands the impl's requirement where that asks one of the items or of what
// takes them in, which the erased witnesses of the traits that take in items fall back to as well
// (`ErasedIterables.swift`): each forwards to the witness it is handed, a value read back as the
// type that one takes and what it gives as the type the adapter says, and an iterator it is handed
// of items read as that one's.

extension Flow {
    /// What it goes on with made another by `transform`, what stops it kept.
    public func mapProceed<Other>(_ transform: (Proceed) -> Other) -> Flow<Other, Stop> {
        switch self {
        case .proceed(let value): return .proceed(transform(value))
        case .stop(let stop): return .stop(stop)
        }
    }
}

/// `Handed`'s `Ord`, of values it holds as another type, at `Target`.
public enum HandedOrd<Handed: OrdWitness, Target>: ErasedOrd {
    public typealias Value = Target
    public typealias Comparing = ErasedOrdComparing<Self>

    public static var erased: any OrdWitness.Type { Handed.self }
}

/// `Handed`'s `PartialOrd`, of values it holds as other types, at `Target` and `TargetOther`.
public enum HandedPartialOrd<Handed: PartialOrdWitness, Target, TargetOther>: ErasedPartialOrd {
    public typealias Value = Target
    public typealias Other = TargetOther

    public static var erased: any PartialOrdWitness.Type { Handed.self }
}

/// `Handed`'s `PartialEq`, of values it holds as other types, at `Target` and `TargetOther`.
public enum HandedPartialEq<Handed: PartialEqWitness, Target, TargetOther>: ErasedPartialEq {
    public typealias Value = Target
    public typealias Other = TargetOther

    public static var erased: any PartialEqWitness.Type { Handed.self }
}

/// `Handed`'s `Copy`, of a value it holds as another type, at `Target`.
public enum HandedCopy<Handed: CopyWitness, Target>: ErasedCopy {
    public typealias Value = Target

    public static var erased: any CopyWitness.Type { Handed.self }
}

/// `Handed`'s `Try`, of a value it holds as another type, at `Target`: what it goes on with and
/// what stops it are `Handed`'s.
public enum HandedTry<Handed: TryWitness, Target>: TryWitness {
    public typealias Value = Target
    public typealias Output = Handed.Output
    public typealias Residual = Handed.Residual

    public static func fromOutput(_ output: Output) throws(Panic) -> Target {
        try Handed.fromOutput(output) as! Target
    }

    public static func branch(_ value: Target) throws(Panic) -> RustResult<Output, Residual> {
        try Handed.branch(value as! Handed.Value)
    }

    public static func fromResidual(_ residual: Residual) throws(Panic) -> Target {
        try Handed.fromResidual(residual) as! Target
    }

    public static func fromResidual(_ residual: Residual, at location: Location) throws(Panic) -> Target {
        try Handed.fromResidual(residual, at: location) as! Target
    }
}

/// `Handed`'s `IntoIterator`, of a value it holds as another type, at `Target`: what it makes is
/// `Handed`'s.
public enum HandedIntoIterator<Handed: IntoIteratorWitness, Target>: IntoIteratorWitness {
    public typealias Value = Target
    public typealias Item = Handed.Item
    public typealias IntoIter = Handed.IntoIter
    public typealias IntoIterBound0 = Handed.IntoIterBound0

    public static func intoIter(_ value: Target) throws(Panic) -> IntoIter {
        try Handed.intoIter(value as! Handed.Value)
    }

    public static func _dropIntoIter(_ iterator: IntoIter) throws(Panic) {
        try Handed._dropIntoIter(iterator)
    }

    public static func _dropValue(_ iterable: Target) throws(Panic) {
        try Handed._dropValue(iterable as! Handed.Value)
    }
}

/// `Handed`'s `IntoIterator`, of items `Item` holds as another type: what it makes is stepped by
/// `Handed`'s impl of `Iterator`, its items read as `Item`.
public enum RecastIntoIteratorItems<Handed: IntoIteratorWitness, Item>: IntoIteratorWitness {
    public typealias Value = Handed.Value
    public typealias IntoIter = Handed.IntoIter
    public typealias IntoIterBound0 = RecastItems<Handed.IntoIterBound0, Item>

    public static func intoIter(_ value: Value) throws(Panic) -> IntoIter {
        try Handed.intoIter(value)
    }

    public static func _dropIntoIter(_ iterator: IntoIter) throws(Panic) {
        try Handed._dropIntoIter(iterator)
    }

    public static func _dropValue(_ iterable: Value) throws(Panic) {
        try Handed._dropValue(iterable)
    }
}

/// `Handed`'s `FromIterator`, made of items `A` holds as another type: the iterable it is made of
/// read as one of `Handed`'s items.
public enum RecastFromIterator<Handed: FromIteratorWitness, A>: FromIteratorWitness {
    public typealias Value = Handed.Value

    public static func fromIter<I, Witness0: IntoIteratorWitness>(
        _ iterable: I, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) -> Value where Witness0.Value == I, Witness0.Item == A {
        try Handed.fromIter(iterable, RecastIntoIteratorItems<Witness0, Handed.A>.self, at: location)
    }
}

/// `Handed`'s `Extend`, taking in items `A` holds as another type.
public enum RecastExtend<Handed: ExtendWitness, A>: ExtendWitness {
    public typealias Value = Handed.Value

    public static func extend<I, Witness0: IntoIteratorWitness>(
        _ value: MutRef<Value>, _ iterable: I, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) where Witness0.Value == I, Witness0.Item == A {
        try Handed.extend(value, iterable, RecastIntoIteratorItems<Witness0, Handed.A>.self, at: location)
    }

    public static func extendOne(
        _ value: MutRef<Value>, _ item: A, _ dropItem: ((A) throws(Panic) -> Void)?, at location: Location
    ) throws(Panic) {
        guard let dropItem else {
            return try Handed.extendOne(value, item as! Handed.A, nil, at: location)
        }
        try Handed.extendOne(value, item as! Handed.A, recastDrop(dropItem, Handed.A.self), at: location)
    }

    public static func extendReserve(_ value: MutRef<Value>, _ additional: Swift.UInt, at location: Location) throws(Panic) {
        try Handed.extendReserve(value, additional, at: location)
    }
}

/// `drop`, of items held as another type, as one of `Held`.
func recastDrop<Item, Held>(
    _ drop: @escaping (Item) throws(Panic) -> Void, _ held: Held.Type
) -> (Held) throws(Panic) -> Void {
    { (item: Held) throws(Panic) -> Void in try drop(item as! Item) }
}

/// `Handed`'s `Sum`, made of items `A` holds as another type.
public enum RecastSum<Handed: SumWitness, A>: SumWitness {
    public typealias Value = Handed.Value

    public static func sum<I, Witness0: IteratorWitness>(
        _ iterator: I, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) -> Value where Witness0.Value == I, Witness0.Item == A {
        try Handed.sum(iterator, RecastItems<Witness0, Handed.A>.self, at: location)
    }
}

/// `Handed`'s `Product`, made of items `A` holds as another type.
public enum RecastProduct<Handed: ProductWitness, A>: ProductWitness {
    public typealias Value = Handed.Value

    public static func product<I, Witness0: IteratorWitness>(
        _ iterator: I, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) -> Value where Witness0.Value == I, Witness0.Item == A {
        try Handed.product(iterator, RecastItems<Witness0, Handed.A>.self, at: location)
    }
}

// The traits of a value of the program's that a function generic code holds was made of that
// gather values of its own type: generic code hands the functions made of them, which the impl
// reads as the values, each through what holds it (`ProgramHolder.swift`).

/// The items of an iterator generic code steps, each what holds a value of the program's, as the
/// values themselves, which `Glue` drops where they are passed over.
public enum ProgramValues<Stepped: IteratorWitness, Glue: DropGlue>: IteratorImplWitness
    where Stepped.Item: ProgramHolder
{
    public typealias Value = Stepped.Value
    public typealias Item = Glue.Value

    static func value(_ held: Stepped.Item?) -> Glue.Value? {
        held.map { (held: Stepped.Item) -> Glue.Value in held.programValue(Glue.Value.self) }
    }

    public static func _dropItem(_ item: Glue.Value) throws(Panic) {
        try Glue.drop(item)
    }

    public static func _dropValue(_ iterator: Stepped.Value) throws(Panic) {
        try Stepped._dropValue(iterator)
    }

    public static func next(_ iterator: MutRef<Stepped.Value>) throws(Panic) -> Glue.Value? {
        value(try Stepped.next(iterator))
    }

    public static func sizeHint(_ iterator: Stepped.Value) throws(Panic) -> SizeHint {
        try Stepped.sizeHint(iterator)
    }
}

/// What generic code makes an iterator of, of what holds values of the program's, as the iterator
/// of the values themselves.
public enum ProgramValuesInto<Gathered: IntoIteratorWitness, Glue: DropGlue>: IntoIteratorWitness
    where Gathered.Item: ProgramHolder
{
    public typealias Value = Gathered.Value
    public typealias Item = Glue.Value
    public typealias IntoIter = Gathered.IntoIter
    public typealias IntoIterBound0 = ProgramValues<Gathered.IntoIterBound0, Glue>

    public static func intoIter(_ value: Gathered.Value) throws(Panic) -> Gathered.IntoIter {
        try Gathered.intoIter(value)
    }

    public static func _dropIntoIter(_ iterator: Gathered.IntoIter) throws(Panic) {
        try Gathered._dropIntoIter(iterator)
    }

    public static func _dropValue(_ iterable: Gathered.Value) throws(Panic) {
        try Gathered._dropValue(iterable)
    }
}

/// The `Sum` of values of the program's own type, of the program's value a function generic code
/// holds was made of.
public struct ProgramSumSelf<Own: SumWitness, Making: ProgramMaking, Glue: DropGlue>: SumWitness
    where Own.Item == Own.Value, Making.Program == Own.Value, Glue.Value == Own.Value
{
    public typealias Value = Making.Held
    public typealias Item = Making.Held

    public static func sum<Iterator, Witness0: IteratorWitness>(_ iterator: Iterator, _ witness0: Witness0.Type, at location: Location)
        throws(Panic) -> Making.Held where Witness0.Value == Iterator, Witness0.Item == Making.Held
    {
        Making.made(try Own.sum(iterator, ProgramValues<Witness0, Glue>.self, at: location))
    }
}

/// The `Product` of values of the program's own type, of the program's value a function generic
/// code holds was made of.
public struct ProgramProductSelf<Own: ProductWitness, Making: ProgramMaking, Glue: DropGlue>: ProductWitness
    where Own.Item == Own.Value, Making.Program == Own.Value, Glue.Value == Own.Value
{
    public typealias Value = Making.Held
    public typealias Item = Making.Held

    public static func product<Iterator, Witness0: IteratorWitness>(_ iterator: Iterator, _ witness0: Witness0.Type, at location: Location)
        throws(Panic) -> Making.Held where Witness0.Value == Iterator, Witness0.Item == Making.Held
    {
        Making.made(try Own.product(iterator, ProgramValues<Witness0, Glue>.self, at: location))
    }
}

/// The `FromIterator` of values of the program's own type, of the program's value a function
/// generic code holds was made of.
public struct ProgramFromIteratorSelf<Own: FromIteratorWitness, Making: ProgramMaking, Glue: DropGlue>:
    FromIteratorWitness
    where Own.Item == Own.Value, Making.Program == Own.Value, Glue.Value == Own.Value
{
    public typealias Value = Making.Held
    public typealias Item = Making.Held

    public static func fromIter<Iterable, Witness0: IntoIteratorWitness>(_ iterable: Iterable, _ witness0: Witness0.Type, at location: Location)
        throws(Panic) -> Making.Held where Witness0.Value == Iterable, Witness0.Item == Making.Held
    {
        Making.made(try Own.fromIter(iterable, ProgramValuesInto<Witness0, Glue>.self, at: location))
    }
}

/// The `Extend` by values of the program's own type, of the program's value a function generic
/// code holds was made of: each extending the place the function holds it in.
public struct ProgramExtendSelf<Own: ExtendWitness, Held: ProgramHolder, Glue: DropGlue>: ExtendWitness
    where Own.Item == Own.Value, Glue.Value == Own.Value
{
    public typealias Value = Held
    public typealias Item = Held

    public static func extend<Iterable, Witness0: IntoIteratorWitness>(
        _ value: MutRef<Held>, _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) where Witness0.Value == Iterable, Witness0.Item == Held {
        try Own.extend(value.value.programPlace(Own.Value.self), iterable, ProgramValuesInto<Witness0, Glue>.self, at: location)
    }

    public static func extendOne(
        _ value: MutRef<Held>, _ item: Held, _ dropItem: ((Held) throws(Panic) -> Void)?, at location: Location
    ) throws(Panic) {
        try Own.extendOne(
            value.value.programPlace(Own.Value.self), item.programValue(Own.Value.self),
            dropItem == nil ? nil : Glue.drop, at: location)
    }

    public static func extendReserve(_ value: MutRef<Held>, _ additional: Swift.UInt, at location: Location) throws(Panic) {
        try Own.extendReserve(value.value.programPlace(Own.Value.self), additional, at: location)
    }
}

/// The glue of a value of the program's, as what its maker makes of it drops it: what a forwarder
/// generic at the value's impl drops values of its type by, which it cannot name otherwise.
public enum ProgramMadeGlue<Making: ProgramMaking>: DropGlue {
    public typealias Value = Making.Program

    public static func drop(_ value: Making.Program) throws(Panic) {
        try Making.made(value).drop()
    }
}

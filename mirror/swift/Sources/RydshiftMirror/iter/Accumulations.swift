// `FromIterator`, `Sum` and `Product` as witnesses, and the standard library's impls of them that
// generic code is handed: each made of what an iterable or an iterator a bound steps gives.

/// `FromIterator<A>` of `Value`, made of the items of an iterable of `A`s.
public protocol FromIteratorWitness<A> {
    associatedtype Value
    associatedtype A
    static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type, at location: Location)
        throws(Panic) -> Value where Witness0.Value == I, Witness0.Item == A
}

/// `Sum<A>` of `Value`, made of the items of an iterator of `A`s.
public protocol SumWitness<A> {
    associatedtype Value
    associatedtype A
    static func sum<I, Witness0: IteratorWitness>(_ iterator: I, _ witness0: Witness0.Type, at location: Location)
        throws(Panic) -> Value where Witness0.Value == I, Witness0.Item == A
}

/// `Product<A>` of `Value`, made of the items of an iterator of `A`s.
public protocol ProductWitness<A> {
    associatedtype Value
    associatedtype A
    static func product<I, Witness0: IteratorWitness>(_ iterator: I, _ witness0: Witness0.Type, at location: Location)
        throws(Panic) -> Value where Witness0.Value == I, Witness0.Item == A
}

extension Unit {
    public enum FromIterator: FromIteratorWitness {
        public typealias Value = Void
        public typealias A = Void

        public static func fromIter<I, Witness0: IntoIteratorWitness>(
            _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == I, Witness0.Item == Void {
            try madeIterator(iterable, witness0).collectUnit()
        }
    }
}

extension Box {
    public enum FromIterator<Element, Items: TableItemsKind>: FromIteratorWitness
        where T == ArraySlice<Element>
    {
        public typealias Value = Box<ArraySlice<Element>>
        public typealias A = Element

        public static func fromIter<I, Witness0: IntoIteratorWitness>(
            _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) -> Value where Witness0.Value == I, Witness0.Item == Element {
            let vector = try Vec<Element>.FromIterator<Items>.fromIter(iterable, witness0, at: location)
            return Box(vector.elements[...])
        }
    }

    /// `FromIterator` of `Box<str>`: text gathered as a string by `Gathering`, then boxed as its
    /// text.
    public enum FromText<Gathering: FromIteratorWitness>: FromIteratorWitness
        where T == Str, Gathering.Value == RustString
    {
        public typealias Value = Box<Str>
        public typealias A = Gathering.A

        public static func fromIter<I, Witness0: IntoIteratorWitness>(
            _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) -> Value where Witness0.Value == I, Witness0.Item == A {
            Box(try Gathering.fromIter(iterable, witness0, at: location).str)
        }
    }
}

extension Cow {
    /// `FromIterator` of `Cow<str>`: text gathered as a string by `Gathering`, held owned.
    public enum FromText<Gathering: FromIteratorWitness>: FromIteratorWitness
        where B == Str, O == RustString, Gathering.Value == RustString
    {
        public typealias Value = Cow<Str, RustString>
        public typealias A = Gathering.A

        public static func fromIter<I, Witness0: IntoIteratorWitness>(
            _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) -> Value where Witness0.Value == I, Witness0.Item == A {
            .Owned(try Gathering.fromIter(iterable, witness0, at: location))
        }
    }
}

extension Rc {
    public enum FromIterator<Element, Items: TableItemsKind>: FromIteratorWitness
        where T == ArraySlice<Element>
    {
        public typealias Value = Rc<ArraySlice<Element>>
        public typealias A = Element

        public static func fromIter<I, Witness0: IntoIteratorWitness>(
            _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) -> Value where Witness0.Value == I, Witness0.Item == Element {
            let vector = try Vec<Element>.FromIterator<Items>.fromIter(iterable, witness0, at: location)
            return Rc(vector.elements[...])
        }
    }
}

extension Cow {
    /// `FromIterator<T>` of `Cow<[T]>`: the vector gathered from the items, held owned.
    public enum FromIterator<Element, Items: TableItemsKind>: FromIteratorWitness
        where B == ArraySlice<Element>, O == Vec<Element>
    {
        public typealias Value = Cow<ArraySlice<Element>, Vec<Element>>
        public typealias A = Element

        public static func fromIter<I, Witness0: IntoIteratorWitness>(
            _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) -> Value where Witness0.Value == I, Witness0.Item == Element {
            .Owned(try Vec<Element>.FromIterator<Items>.fromIter(iterable, witness0, at: location))
        }
    }
}

/// A `FromIterator` implemented as `Default` followed by `Extend`, including a tuple's.
public struct FromDefaultExtend<
    Making: DefaultWitness, Extending: ExtendWitness, Glue: DropGlue
>: FromIteratorWitness where Making.Value == Extending.Value, Glue.Value == Making.Value {
    public typealias Value = Making.Value
    public typealias A = Extending.A

    public static func fromIter<I, Witness0: IntoIteratorWitness>(
        _ iterable: I, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) -> Value where Witness0.Value == I, Witness0.Item == A {
        var value = try Making.default()
        let place = MutRef(get: { value }, set: { (written: Value) in value = written })
        do {
            try Extending.extend(place, iterable, witness0, at: location)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try Glue.drop(value) }
            throw panic
        }
        return value
    }
}

/// What `into_iter` of `iterable` makes, as an iterator of the runtime's: the one it is where it
/// is the standard library's, and otherwise one its impl steps.
func madeIterator<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type)
    throws(Panic) -> Iter<Witness0.Item> where Witness0.Value == I
{
    let made = try Witness0.intoIter(iterable)
    if let iterator = made as? Iter<Witness0.Item> { return iterator }
    return SteppedOwning<Witness0.IntoIterBound0>(made, Witness0._dropIntoIter)
}

/// `fold(initial, combine)` of `iterator`, dispatched through its impl.
func foldStepped<I, Witness0: IteratorWitness, Total>(
    _ iterator: I, _ witness0: Witness0.Type, _ initial: Total,
    _ combine: (Total, Witness0.Item) throws(Panic) -> Total
) throws(Panic) -> Total where Witness0.Value == I {
    try withoutActuallyEscaping(combine) {
        (escaped: @escaping (Total, Witness0.Item) throws(Panic) -> Total) throws(Panic) -> Total in
        try Witness0.fold(iterator, initial, Owning(escaped, drop: nil))
    }
}

extension Vec {
    /// `FromIterator<T>` of a vector.
    public enum FromIterator<Items: TableItemsKind>: FromIteratorWitness {
        public typealias Value = Vec<T>
        public typealias A = T

        public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> Vec<T> where Witness0.Value == I, Witness0.Item == T
        {
            try madeIterator(iterable, witness0).collectVec(VecGrowth(Items.self))
        }
    }

    /// `FromIterator<Option<T>>` of `Option<Vec<T>>`: the payloads, until one is `None`.
    public enum FromOptions<Items: TableItemsKind>: FromIteratorWitness {
        public typealias Value = Vec<T>?
        public typealias A = T?

        public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> Vec<T>? where Witness0.Value == I, Witness0.Item == T?
        {
            try madeIterator(iterable, witness0).collectOptionVec(VecGrowth(Items.self))
        }
    }

    /// `FromIterator<Result<T, E>>` of `Result<Vec<T>, E>`: what is `Ok`, until one is an `Err`.
    public enum FromResults<E, Items: TableItemsKind>: FromIteratorWitness {
        public typealias Value = RustResult<Vec<T>, E>
        public typealias A = RustResult<T, E>

        public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> RustResult<Vec<T>, E> where Witness0.Value == I, Witness0.Item == RustResult<T, E>
        {
            try madeIterator(iterable, witness0).collectResultVec(VecGrowth(Items.self))
        }
    }
}

extension RustString {
    /// `FromIterator<char>` of `String`.
    public enum FromChars: FromIteratorWitness {
        public typealias Value = RustString
        public typealias A = Unicode.Scalar

        public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> RustString where Witness0.Value == I, Witness0.Item == Unicode.Scalar
        {
            try madeIterator(iterable, witness0).collectString()
        }
    }

    /// `FromIterator<&str>` of `String`.
    public enum FromStrs: FromIteratorWitness {
        public typealias Value = RustString
        public typealias A = Str

        public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> RustString where Witness0.Value == I, Witness0.Item == Str
        {
            try madeIterator(iterable, witness0).collectString()
        }
    }

    /// `FromIterator<String>` of `String`.
    public enum FromStrings: FromIteratorWitness {
        public typealias Value = RustString
        public typealias A = RustString

        public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> RustString where Witness0.Value == I, Witness0.Item == RustString
        {
            try madeIterator(iterable, witness0).collectString()
        }
    }

    /// `FromIterator<Cow<str>>` of `String`.
    public enum FromCows: FromIteratorWitness {
        public typealias Value = RustString
        public typealias A = Cow<Str, RustString>

        public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> RustString where Witness0.Value == I, Witness0.Item == Cow<Str, RustString>
        {
            try madeIterator(iterable, witness0).collectString()
        }
    }

    /// `FromIterator<Box<str>>` of `String`.
    public enum FromBoxes: FromIteratorWitness {
        public typealias Value = RustString
        public typealias A = Box<Str>

        public static func fromIter<I, Witness0: IntoIteratorWitness>(
            _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) -> RustString where Witness0.Value == I, Witness0.Item == Box<Str> {
            let result = RustString()
            try result.extendBoxes(try madeIterator(iterable, witness0))
            return result
        }
    }
}

/// `Sum` of an integer: a fold from zero by its `Add`, which checks for overflow where the crate
/// does, as the standard library's inherits the crate's checks.
public enum IntegerSum<Adding: AddWitness>: SumWitness
where Adding.Value: FixedWidthInteger, Adding.Rhs == Adding.Value, Adding.Output == Adding.Value {
    public typealias Value = Adding.Value
    public typealias A = Adding.Value

    public static func sum<I, Witness0: IteratorWitness>(_ iterator: I, _ witness0: Witness0.Type, at location: Location)
        throws(Panic) -> Adding.Value where Witness0.Value == I, Witness0.Item == Adding.Value
    {
        try foldStepped(iterator, witness0, 0) { (total: Adding.Value, item: Adding.Value) throws(Panic) in
            try Adding.add(total, item, at: IntegerPanicLocations.sum(Adding.Value.self))
        }
    }
}

/// `Sum` of a float: a fold from negative zero by its `Add`.
public enum FloatSum<Adding: AddWitness>: SumWitness
where Adding.Value: BinaryFloatingPoint, Adding.Rhs == Adding.Value, Adding.Output == Adding.Value {
    public typealias Value = Adding.Value
    public typealias A = Adding.Value

    public static func sum<I, Witness0: IteratorWitness>(_ iterator: I, _ witness0: Witness0.Type, at location: Location)
        throws(Panic) -> Adding.Value where Witness0.Value == I, Witness0.Item == Adding.Value
    {
        try foldStepped(iterator, witness0, -Adding.Value.zero) { (total: Adding.Value, item: Adding.Value) throws(Panic) in
            try Adding.add(
                total, item, at: StdLocations.current.iterators.integerSumI8Overflow)
        }
    }
}

/// `Product` of a number: a fold from one by its `Mul`, which checks for overflow where the crate
/// does.
public enum NumberProduct<Multiplying: MulWitness>: ProductWitness
where Multiplying.Value: Numeric, Multiplying.Rhs == Multiplying.Value, Multiplying.Output == Multiplying.Value {
    public typealias Value = Multiplying.Value
    public typealias A = Multiplying.Value

    public static func product<I, Witness0: IteratorWitness>(_ iterator: I, _ witness0: Witness0.Type, at location: Location)
        throws(Panic) -> Multiplying.Value where Witness0.Value == I, Witness0.Item == Multiplying.Value
    {
        try foldStepped(iterator, witness0, 1) { (total: Multiplying.Value, item: Multiplying.Value) throws(Panic) in
            if let location = IntegerPanicLocations.product(Multiplying.Value.self) {
                return try Multiplying.mul(total, item, at: location)
            }
            return try Multiplying.mul(
                total, item, at: StdLocations.current.iterators.integerProductI8Overflow)
        }
    }
}

extension Option {
    public enum Sum<Inner: SumWitness>: SumWitness where Inner.Value == T {
        public typealias Value = T?
        public typealias A = Inner.A?

        public static func sum<I, Witness0: IteratorWitness>(_ iterator: I, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> T? where Witness0.Value == I, Witness0.Item == Inner.A?
        {
            let source = SteppedOwning<Witness0>(iterator, Witness0._dropValue)
            let shunt = Shunt(source, optionBranch, someOf)
            let total = try Inner.sum(shunt, Iterating<Inner.A>.self, at: StdLocations.current.iterators.sumSum)
            return shunt.residual == nil ? total : nil
        }
    }

    public enum Product<Inner: ProductWitness>: ProductWitness where Inner.Value == T {
        public typealias Value = T?
        public typealias A = Inner.A?

        public static func product<I, Witness0: IteratorWitness>(_ iterator: I, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> T? where Witness0.Value == I, Witness0.Item == Inner.A?
        {
            let source = SteppedOwning<Witness0>(iterator, Witness0._dropValue)
            let shunt = Shunt(source, optionBranch, someOf)
            let total = try Inner.product(shunt, Iterating<Inner.A>.self, at: StdLocations.current.iterators.productProduct)
            return shunt.residual == nil ? total : nil
        }
    }
}

extension RustResult {
    public enum Sum<Inner: SumWitness>: SumWitness where Inner.Value == T {
        public typealias Value = RustResult<T, E>
        public typealias A = RustResult<Inner.A, E>

        public static func sum<I, Witness0: IteratorWitness>(_ iterator: I, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> Value where Witness0.Value == I, Witness0.Item == A
        {
            let source = SteppedOwning<Witness0>(iterator, Witness0._dropValue)
            let shunt = Shunt(source, resultBranch, okOf)
            let total = try Inner.sum(shunt, Iterating<Inner.A>.self, at: StdLocations.current.iterators.sumSum)
            if let failure = shunt.residual { return .err(failure) }
            return .ok(total)
        }
    }

    public enum Product<Inner: ProductWitness>: ProductWitness where Inner.Value == T {
        public typealias Value = RustResult<T, E>
        public typealias A = RustResult<Inner.A, E>

        public static func product<I, Witness0: IteratorWitness>(_ iterator: I, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> Value where Witness0.Value == I, Witness0.Item == A
        {
            let source = SteppedOwning<Witness0>(iterator, Witness0._dropValue)
            let shunt = Shunt(source, resultBranch, okOf)
            let total = try Inner.product(shunt, Iterating<Inner.A>.self, at: StdLocations.current.iterators.productProduct)
            if let failure = shunt.residual { return .err(failure) }
            return .ok(total)
        }
    }
}

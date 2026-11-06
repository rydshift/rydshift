// `FromIterator`, `Sum` and `Product` as witnesses, and the standard library's impls of them that
// generic code is handed: each made of what an iterable or an iterator a bound steps gives.

/// `FromIterator<A>` of `Value`, made of the items of an iterable of `A`s.
public protocol FromIteratorWitness {
    associatedtype Value
    associatedtype A
    static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type)
        throws(Panic) -> Value where Witness0.Value == I, Witness0.Item == A
}

/// `Sum<A>` of `Value`, made of the items of an iterator of `A`s.
public protocol SumWitness {
    associatedtype Value
    associatedtype A
    static func sum<I, Witness0: IteratorWitness>(_ iterator: I, _ witness0: Witness0.Type)
        throws(Panic) -> Value where Witness0.Value == I, Witness0.Item == A
}

/// `Product<A>` of `Value`, made of the items of an iterator of `A`s.
public protocol ProductWitness {
    associatedtype Value
    associatedtype A
    static func product<I, Witness0: IteratorWitness>(_ iterator: I, _ witness0: Witness0.Type)
        throws(Panic) -> Value where Witness0.Value == I, Witness0.Item == A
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

        public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type)
            throws(Panic) -> Vec<T> where Witness0.Value == I, Witness0.Item == T
        {
            try madeIterator(iterable, witness0).collectVec(VecGrowth(Items.self))
        }
    }

    /// `FromIterator<Option<T>>` of `Option<Vec<T>>`: the payloads, until one is `None`.
    public enum FromOptions<Items: TableItemsKind>: FromIteratorWitness {
        public typealias Value = Vec<T>?
        public typealias A = T?

        public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type)
            throws(Panic) -> Vec<T>? where Witness0.Value == I, Witness0.Item == T?
        {
            try madeIterator(iterable, witness0).collectOptionVec(VecGrowth(Items.self))
        }
    }

    /// `FromIterator<Result<T, E>>` of `Result<Vec<T>, E>`: what is `Ok`, until one is an `Err`.
    public enum FromResults<E, Items: TableItemsKind>: FromIteratorWitness {
        public typealias Value = RustResult<Vec<T>, E>
        public typealias A = RustResult<T, E>

        public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type)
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

        public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type)
            throws(Panic) -> RustString where Witness0.Value == I, Witness0.Item == Unicode.Scalar
        {
            try madeIterator(iterable, witness0).collectString()
        }
    }

    /// `FromIterator<&str>` of `String`.
    public enum FromStrs: FromIteratorWitness {
        public typealias Value = RustString
        public typealias A = Str

        public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type)
            throws(Panic) -> RustString where Witness0.Value == I, Witness0.Item == Str
        {
            try madeIterator(iterable, witness0).collectString()
        }
    }

    /// `FromIterator<String>` of `String`.
    public enum FromStrings: FromIteratorWitness {
        public typealias Value = RustString
        public typealias A = RustString

        public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type)
            throws(Panic) -> RustString where Witness0.Value == I, Witness0.Item == RustString
        {
            try madeIterator(iterable, witness0).collectString()
        }
    }
}

/// `Sum` of an integer: a fold from zero by its `Add`, which checks for overflow where the crate
/// does, as the standard library's inherits the crate's checks.
public enum IntegerSum<Adding: AddWitness>: SumWitness
where Adding.Value: FixedWidthInteger, Adding.Rhs == Adding.Value, Adding.Output == Adding.Value {
    public typealias Value = Adding.Value
    public typealias A = Adding.Value

    public static func sum<I, Witness0: IteratorWitness>(_ iterator: I, _ witness0: Witness0.Type)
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

    public static func sum<I, Witness0: IteratorWitness>(_ iterator: I, _ witness0: Witness0.Type)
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

    public static func product<I, Witness0: IteratorWitness>(_ iterator: I, _ witness0: Witness0.Type)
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

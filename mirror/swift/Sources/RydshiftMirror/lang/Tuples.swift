// The standard library's impls for tuples of two fields or more, each over the impls of its
// fields, in their order. A witness of a tuple is a type no value is made of: Swift declares
// type packs in structs alone.

/// `Debug`: the fields between parentheses, as `debug_tuple("")` writes them.
public struct TupleDebug<each Field: DebugWitness>: DebugWitness {
    public typealias Value = (repeat (each Field).Value)

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        var fields: [DynDebug] = []
        for (field, witness) in repeat (each value, (each Field).self) {
            fields.append(DynDebug { (inner: Formatter) throws(Panic) in try witness.fmt(field, inner) })
        }
        return try Formatter.debugTuple(formatter, Str(""), fields)
    }
}

public struct TupleClone<each Field: CloneWitness>: CloneWitness {
    public typealias Value = (repeat (each Field).Value)

    public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
        (repeat try (each Field).clone(
            each value, at: StdLocations.current.library.tupleCloneField))
    }
}

/// A clone witness that can drop a clone it made.
public protocol DroppingCloneWitness {
    associatedtype Value
    static func clone(_ value: Value) throws(Panic) -> Value
    static func drop(_ value: Value) throws(Panic)
}

/// A clone witness paired with the glue that drops a clone it made.
public enum DroppingClone<Cloning: CloneWitness, Glue: DropGlue>: DroppingCloneWitness
where Cloning.Value == Glue.Value {
    public typealias Value = Cloning.Value

    public static func clone(_ value: Value) throws(Panic) -> Value {
        try Cloning.clone(value, at: StdLocations.current.library.tupleCloneField)
    }

    public static func drop(_ value: Value) throws(Panic) {
        try Glue.drop(value)
    }
}

/// Completed heterogeneous field clones, as cleanup closures in their construction order.
private final class TupleCloneCleanup {
    private var drops: [() throws(Panic) -> Void] = []

    func clone<Witness: DroppingCloneWitness>(
        _ witness: Witness.Type, _ value: Witness.Value
    ) throws(Panic) -> Witness.Value {
        let cloned = try Witness.clone(value)
        let box = TupleCloneBox<Witness>(cloned)
        drops.append(box.drop)
        return cloned
    }

    func forget() {
        drops.removeAll()
    }

    func unwind(_ panic: Panic) {
        Panics.unwinding(panic) { () throws(Panic) -> Void in
            for drop in drops.reversed() {
                try drop()
            }
        }
    }
}

/// One completed clone, boxed before its drop is type-erased as a cleanup function.
private final class TupleCloneBox<Witness: DroppingCloneWitness> {
    private let value: Witness.Value

    init(_ value: Witness.Value) {
        self.value = value
    }

    func drop() throws(Panic) {
        try Witness.drop(value)
    }
}

/// A tuple clone that drops completed fields, last first, if a later field's clone panics.
public struct DroppingTupleClone<each Field: DroppingCloneWitness>: CloneWitness {
    public typealias Value = (repeat (each Field).Value)

    public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
        let cleanup = TupleCloneCleanup()
        do throws(Panic) {
            let cloned: Value = (repeat try cleanup.clone((each Field).self, each value))
            cleanup.forget()
            return cloned
        } catch let panic {
            cleanup.unwind(panic)
            throw panic
        }
    }
}

public struct TupleDefault<each Field: DefaultWitness>: DefaultWitness {
    public typealias Value = (repeat (each Field).Value)

    public static func `default`() throws(Panic) -> Value {
        (repeat try (each Field).default())
    }
}

/// A field of a tuple an `Extend` extends, by its impl's witness, which drops its part of an item
/// where the field before it panicked.
public protocol TupleExtendField: ExtendWitness {
    static func dropPart(_ part: Item) throws(Panic)
}

/// The field `Field` extends, whose part of an item `Glue` drops.
public enum ExtendedField<Field: ExtendWitness, Glue: DropGlue>: TupleExtendField where Glue.Value == Field.Item {
    public typealias Value = Field.Value
    public typealias Item = Field.Item

    public static func extend<Iterable, Witness0: IntoIteratorWitness>(
        _ value: MutRef<Value>, _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) where Witness0.Value == Iterable, Witness0.Item == Item {
        try Field.extend(value, iterable, witness0, at: location)
    }

    public static func extendOne(
        _ value: MutRef<Value>, _ item: Item, _ dropItem: ((Item) throws(Panic) -> Void)?, at location: Location
    ) throws(Panic) {
        try Field.extendOne(value, item, dropItem, at: location)
    }

    public static func extendReserve(_ value: MutRef<Value>, _ additional: Swift.UInt, at location: Location) throws(Panic) {
        try Field.extendReserve(value, additional, at: location)
    }

    public static func dropPart(_ part: Item) throws(Panic) {
        try Glue.drop(part)
    }
}

/// `Extend<(A, B, ...)>` of a tuple, as Rust's `default_extend`: each field reserves for the
/// hint's lower bound, then a `for_each` hands each field its part of every item, through
/// `extend_one_unchecked`'s default where the iterator is `TrustedLen` with an upper bound. A panic
/// of one field's `extend_one` drops the parts of the fields after it. Each field's method is
/// called where the tuple's impl calls it.
public struct TupleExtend<each Field: TupleExtendField>: ExtendWitness {
    public typealias Value = (repeat (each Field).Value)
    public typealias Item = (repeat (each Field).Item)

    public static func extend<Iterable, Witness0: IntoIteratorWitness>(
        _ value: MutRef<Value>, _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) where Witness0.Value == Iterable, Witness0.Item == Item {
        try extendIterator(value, try madeIterator(iterable, witness0))
    }

    public static func extendIterator(_ value: MutRef<Value>, _ items: Iter<Item>) throws(Panic) {
        try items.owning { () throws(Panic) in
            let (lower, upper) = try items.sizeHint(at: StdLocations.current.iterators.tupleExtendSizeHint)
            if lower > 0 { try extendReserve(value, lower, at: StdLocations.current.iterators.tupleExtendReserve) }
            let site = items.trustedLen && upper != nil ? StdLocations.current.iterators.extendOneUncheckedExtendOne : StdLocations.current.iterators.tupleExtendOne
            try items.forEach({ (item: Item) throws(Panic) in
                var panicked: Panic? = nil
                let current = value.value
                value.value = (repeat extendedPart(each current, each item, (each Field).self, site, &panicked))
                if let panicked { throw panicked }
            }, at: StdLocations.current.iterators.tupleExtendForEach)
        }
        try items.drop()
    }

    /// Each field's `extend_one` of its part, as the tuple's own does.
    public static func extendOne(
        _ value: MutRef<Value>, _ item: Item, _ dropItem: ((Item) throws(Panic) -> Void)?, at location: Location
    ) throws(Panic) {
        var panicked: Panic? = nil
        let current = value.value
        value.value = (repeat extendedPart(each current, each item, (each Field).self, StdLocations.current.iterators.tupleExtendOne, &panicked))
        if let panicked { throw panicked }
    }

    /// Each field's `extend_reserve`, as the tuple's own does.
    public static func extendReserve(_ value: MutRef<Value>, _ additional: Swift.UInt, at location: Location) throws(Panic) {
        var panicked: Panic? = nil
        let current = value.value
        value.value = (repeat reservedPart(each current, additional, (each Field).self, StdLocations.current.iterators.tupleExtendReserve, &panicked))
        if let panicked { throw panicked }
    }

    /// A field extended by its part, called at `location`, or, once a field before it panicked, its
    /// part dropped.
    private static func extendedPart<Witness: TupleExtendField>(
        _ value: Witness.Value, _ item: Witness.Item, _ witness: Witness.Type, _ location: Location,
        _ panicked: inout Panic?
    ) -> Witness.Value {
        if let panic = panicked {
            Panics.unwinding(panic) { () throws(Panic) in try Witness.dropPart(item) }
            return value
        }
        var result = value
        let place = MutRef(get: { result }, set: { value in result = value })
        do throws(Panic) {
            try Witness.extendOne(place, item, Witness.dropPart, at: location)
        } catch {
            panicked = error
        }
        return result
    }

    /// A field reserved for, called at `location`, or left as it is once a field before it panicked.
    private static func reservedPart<Witness: ExtendWitness>(
        _ value: Witness.Value, _ additional: Swift.UInt, _ witness: Witness.Type, _ location: Location,
        _ panicked: inout Panic?
    ) -> Witness.Value {
        guard panicked == nil else { return value }
        var result = value
        let place = MutRef(get: { result }, set: { value in result = value })
        do throws(Panic) {
            try Witness.extendReserve(place, additional, at: location)
        } catch {
            panicked = error
        }
        return result
    }
}

/// `Extend<(A,)>` of a tuple of one field, as Rust's: each method forwards to the field's own, and
/// `extend` hands it an iterator of the items' parts.
public enum SingleExtend<Field: ExtendWitness>: ExtendWitness {
    public typealias Value = Tuple1<Field.Value>
    public typealias Item = Tuple1<Field.Item>

    public static func extend<Iterator, Witness0: IntoIteratorWitness>(
        _ value: MutRef<Value>, _ iterable: Iterator, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) where Witness0.Value == Iterator, Witness0.Item == Item {
        let parts = try madeIterator(iterable, witness0).map { (item: Item) throws(Panic) -> Field.Item in item._0 }
        try Field.extend(
            field(value), parts, Iterable<IteratingAs<Field.Item, MapIter<Item, Field.Item>>>.self,
            at: StdLocations.current.iterators.singleExtendExtend)
    }

    public static func extendOne(
        _ value: MutRef<Value>, _ item: Item, _ dropItem: ((Item) throws(Panic) -> Void)?, at location: Location
    ) throws(Panic) {
        var dropPart: ((Field.Item) throws(Panic) -> Void)? = nil
        if let dropItem {
            dropPart = { (part: Field.Item) throws(Panic) -> Void in try dropItem(Tuple1(part)) }
        }
        try Field.extendOne(field(value), item._0, dropPart, at: StdLocations.current.iterators.singleExtendOne)
    }

    public static func extendReserve(_ value: MutRef<Value>, _ additional: Swift.UInt, at location: Location) throws(Panic) {
        try Field.extendReserve(field(value), additional, at: StdLocations.current.iterators.singleExtendReserve)
    }

    /// The place of the field of the tuple at `value`.
    private static func field(_ value: MutRef<Value>) -> MutRef<Field.Value> {
        MutRef(get: { value.value._0 }, set: { (written: Field.Value) in value.value._0 = written })
    }
}

/// `FromIterator<(A,)>` of a tuple of one field, as Rust's: the field made by `Making`, then
/// extended by `Extending` with the items' parts, dropped by `Glue` where that panics.
public enum SingleFromIterator<Making: DefaultWitness, Extending: ExtendWitness, Glue: DropGlue>: FromIteratorWitness
where Making.Value == Extending.Value, Glue.Value == Making.Value {
    public typealias Value = Tuple1<Making.Value>
    public typealias Item = Tuple1<Extending.Item>

    public static func fromIter<Iterator, Witness0: IntoIteratorWitness>(
        _ iterable: Iterator, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) -> Value where Witness0.Value == Iterator, Witness0.Item == Item {
        var field = try Making.default()
        let place = MutRef(get: { field }, set: { (written: Making.Value) in field = written })
        do throws(Panic) {
            let parts = try madeIterator(iterable, witness0).map { (item: Item) throws(Panic) -> Extending.Item in item._0 }
            try Extending.extend(
                place, parts, Iterable<IteratingAs<Extending.Item, MapIter<Item, Extending.Item>>>.self,
                at: StdLocations.current.iterators.singleFromIterExtend)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try Glue.drop(field) }
            throw panic
        }
        return Tuple1(field)
    }
}

public struct TupleCopy<each Field: CopyWitness>: CopyWitness {
    public typealias Value = (repeat (each Field).Value)

    public static func copy(_ value: Value) -> Value {
        (repeat (each Field).copy(each value))
    }
}

/// `PartialEq`: `eq` while each field is equal, and `ne` until one is not, as Rust's chain
/// `&&` and `||` over its fields.
public struct TuplePartialEq<each Field: PartialEqWitness>: PartialEqWitness {
    public typealias Value = (repeat (each Field).Value)
    public typealias Other = (repeat (each Field).Other)

    public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        for (field, compared, witness) in repeat (each value, each other, (each Field).self) {
            if !(try witness.eq(
                field, compared, at: StdLocations.current.library.tupleEqField)) { return false }
        }
        return true
    }

    public static func ne(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
        for (field, compared, witness) in repeat (each value, each other, (each Field).self) {
            if try witness.ne(field, compared) { return true }
        }
        return false
    }
}

/// `PartialOrd`, lexically: `partial_cmp` field by field until one is not equal, and each
/// comparison the chaining comparison of each field but the last, whose own it is.
public struct TuplePartialOrd<each Field: PartialOrdWitness>: PartialOrdWitness {
    public typealias Value = (repeat (each Field).Value)
    public typealias Other = (repeat (each Field).Other)

    public static func partialCmp(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Ordering? {
        for (field, compared, witness) in repeat (each value, each other, (each Field).self) {
            let ordering = try witness.partialCmp(
                field, compared, at: StdLocations.current.library.tuplePartialCmpField)
            if ordering != .Equal { return ordering }
        }
        return .Equal
    }

    // Each comparison loops over the fields itself: Swift's compiler fails on a tuple of a
    // type pack handed to another function.
    public static func lt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        var remaining = 0
        for _ in repeat each value { remaining += 1 }
        for (field, compared, witness) in repeat (each value, each other, (each Field).self) {
            remaining -= 1
            if remaining == 0 {
                return try witness.lt(
                    field, compared, at: StdLocations.current.library.tupleLtLastField)
            }
            if let decided = try witness.chainingLess(field, compared) { return decided }
        }
        return false
    }

    public static func le(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        var remaining = 0
        for _ in repeat each value { remaining += 1 }
        for (field, compared, witness) in repeat (each value, each other, (each Field).self) {
            remaining -= 1
            if remaining == 0 {
                return try witness.le(
                    field, compared, at: StdLocations.current.library.tupleLeLastField)
            }
            if let decided = try witness.chainingLess(field, compared) { return decided }
        }
        return false
    }

    public static func gt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        var remaining = 0
        for _ in repeat each value { remaining += 1 }
        for (field, compared, witness) in repeat (each value, each other, (each Field).self) {
            remaining -= 1
            if remaining == 0 {
                return try witness.gt(
                    field, compared, at: StdLocations.current.library.tupleGtLastField)
            }
            if let decided = try witness.chainingGreater(field, compared) { return decided }
        }
        return false
    }

    public static func ge(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        var remaining = 0
        for _ in repeat each value { remaining += 1 }
        for (field, compared, witness) in repeat (each value, each other, (each Field).self) {
            remaining -= 1
            if remaining == 0 {
                return try witness.ge(
                    field, compared, at: StdLocations.current.library.tupleGeLastField)
            }
            if let decided = try witness.chainingGreater(field, compared) { return decided }
        }
        return false
    }

    public static func chainingLess(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
        for (field, compared, witness) in repeat (each value, each other, (each Field).self) {
            if let decided = try witness.chainingLess(field, compared) { return decided }
        }
        return nil
    }

    public static func chainingGreater(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
        for (field, compared, witness) in repeat (each value, each other, (each Field).self) {
            if let decided = try witness.chainingGreater(field, compared) { return decided }
        }
        return nil
    }
}

/// `Ord`: `cmp` field by field until one is not equal.
public struct TupleOrd<each Field: OrdWitness>: OrdWitness {
    public typealias Value = (repeat (each Field).Value)
    public typealias Comparing = TuplePartialOrd<repeat (each Field).Comparing>

    public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
        for (field, compared, witness) in repeat (each value, each other, (each Field).self) {
            let ordering = try witness.cmp(field, compared)
            if ordering != .Equal { return ordering }
        }
        return .Equal
    }
}

/// `cmp::max_by`, `min_by`, `max_by_key` and `min_by_key`: which of two values a comparison or
/// a key chooses, as Rust's choose, the second's key made first.
public enum Cmp {
    public static func maxBy<Element>(_ first: Element, _ second: Element, _ compare: (Element, Element) throws(Panic) -> Ordering)
        throws(Panic) -> Element
    {
        try compare(first, second) == .Greater ? first : second
    }

    public static func minBy<Element>(_ first: Element, _ second: Element, _ compare: (Element, Element) throws(Panic) -> Ordering)
        throws(Panic) -> Element
    {
        try compare(first, second) != .Greater ? first : second
    }

    /// `if f(&v2) < f(&v1) { v1 } else { v2 }`, `<` the keys' `PartialOrd::lt`.
    public static func maxByKey<Element, Key, Ordered: PartialOrdWitness>(
        _ first: Element, _ second: Element, _ key: @escaping (Element) throws(Panic) -> Key, _ ordering: Ordered.Type
    ) throws(Panic) -> Element where Ordered.Value == Key, Ordered.Other == Key {
        try maxByKey(first, second, key, ordering, nil, nil)
    }

    public static func maxByKey<Element, Key, Ordered: PartialOrdWitness>(
        _ first: Element, _ second: Element, _ key: @escaping (Element) throws(Panic) -> Key, _ ordering: Ordered.Type,
        _ dropValue: @escaping (Element) throws(Panic) -> Void
    ) throws(Panic) -> Element where Ordered.Value == Key, Ordered.Other == Key {
        try maxByKey(first, second, key, ordering, nil, dropValue)
    }

    public static func maxByKey<Element, Key, Ordered: PartialOrdWitness>(
        _ first: Element, _ second: Element, _ key: @escaping (Element) throws(Panic) -> Key, _ ordering: Ordered.Type,
        _ dropKey: ((Key) throws(Panic) -> Void)?,
        _ dropValue: ((Element) throws(Panic) -> Void)?,
        _ dropClosure: (() throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Element where Ordered.Value == Key, Ordered.Other == Key {
        let chooses = { () throws(Panic) in
            try compareKeys(first, second, key, dropKey) { (later: Key, earlier: Key) throws(Panic) in
                try Ordered.lt(later, earlier, at: StdLocations.current.library.maxByKeyCompare)
            }
        }
        if let dropValue { return try chosen(first, second, dropValue, dropClosure, chooses) }
        let firstChosen = try chooses()
        try dropClosure?()
        return firstChosen ? first : second
    }

    /// `if f(&v2) < f(&v1) { v2 } else { v1 }`.
    public static func minByKey<Element, Key, Ordered: PartialOrdWitness>(
        _ first: Element, _ second: Element, _ key: @escaping (Element) throws(Panic) -> Key, _ ordering: Ordered.Type
    ) throws(Panic) -> Element where Ordered.Value == Key, Ordered.Other == Key {
        try minByKey(first, second, key, ordering, nil, nil)
    }

    public static func minByKey<Element, Key, Ordered: PartialOrdWitness>(
        _ first: Element, _ second: Element, _ key: @escaping (Element) throws(Panic) -> Key, _ ordering: Ordered.Type,
        _ dropValue: @escaping (Element) throws(Panic) -> Void
    ) throws(Panic) -> Element where Ordered.Value == Key, Ordered.Other == Key {
        try minByKey(first, second, key, ordering, nil, dropValue)
    }

    public static func minByKey<Element, Key, Ordered: PartialOrdWitness>(
        _ first: Element, _ second: Element, _ key: @escaping (Element) throws(Panic) -> Key, _ ordering: Ordered.Type,
        _ dropKey: ((Key) throws(Panic) -> Void)?,
        _ dropValue: ((Element) throws(Panic) -> Void)?,
        _ dropClosure: (() throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Element where Ordered.Value == Key, Ordered.Other == Key {
        let chooses = { () throws(Panic) in
            try compareKeys(first, second, key, dropKey) { (later: Key, earlier: Key) throws(Panic) in
                !(try Ordered.lt(later, earlier, at: StdLocations.current.library.minByKeyCompare))
            }
        }
        if let dropValue { return try chosen(first, second, dropValue, dropClosure, chooses) }
        let firstChosen = try chooses()
        try dropClosure?()
        return firstChosen ? first : second
    }

    /// Makes the second key, then the first, and drops them in reverse construction order after
    /// comparison or while a panic unwinds.
    static func compareKeys<Element, Key>(
        _ first: Element, _ second: Element, _ key: (Element) throws(Panic) -> Key,
        _ dropKey: ((Key) throws(Panic) -> Void)?,
        _ compare: (Key, Key) throws(Panic) -> Swift.Bool
    ) throws(Panic) -> Swift.Bool {
        let later = try key(second)
        let earlier: Key
        do throws(Panic) {
            earlier = try key(first)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try dropKey?(later) }
            throw panic
        }
        let result: Swift.Bool
        do throws(Panic) {
            result = try compare(later, earlier)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Panics.withCleanup({ () throws(Panic) in try dropKey?(earlier) }) {
                    () throws(Panic) in try dropKey?(later)
                }
            }
            throw panic
        }
        try Panics.withCleanup({ () throws(Panic) in try dropKey?(earlier) }) {
            () throws(Panic) in try dropKey?(later)
        }
        return result
    }
}

/// The same of values with glue, `dropValue`: the one not chosen is dropped once the choice is
/// made, and both, the second first, as a comparison or a key panics, as Rust drops its
/// parameters in reverse.
extension Cmp {
    /// `chosen` asked which of `first` and `second` to give, the other dropped.
    static func chosen<Element>(
        _ first: Element, _ second: Element, _ dropValue: (Element) throws(Panic) -> Void,
        _ dropClosure: (() throws(Panic) -> Void)? = nil,
        _ chooses: () throws(Panic) -> Swift.Bool
    ) throws(Panic) -> Element {
        let firstChosen: Swift.Bool
        do {
            firstChosen = try chooses()
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Panics.withCleanup({ () throws(Panic) in try dropClosure?() }) {
                    () throws(Panic) in try Panics.dropAll([second, first], dropValue)
                }
            }
            throw panic
        }
        try dropClosure?()
        try dropValue(firstChosen ? second : first)
        return firstChosen ? first : second
    }

    public static func maxBy<Element>(
        _ first: Element, _ second: Element, _ compare: (Element, Element) throws(Panic) -> Ordering,
        _ dropValue: (Element) throws(Panic) -> Void
    ) throws(Panic) -> Element {
        try chosen(first, second, dropValue) { () throws(Panic) in try compare(first, second) == .Greater }
    }

    public static func maxBy<Element>(
        _ first: Element, _ second: Element, _ compare: (Element, Element) throws(Panic) -> Ordering,
        _ dropValue: ((Element) throws(Panic) -> Void)?,
        _ dropClosure: @escaping () throws(Panic) -> Void
    ) throws(Panic) -> Element {
        if let dropValue {
            return try chosen(first, second, dropValue, dropClosure) {
                () throws(Panic) in try compare(first, second) == .Greater
            }
        }
        let firstChosen = try compare(first, second) == .Greater
        try dropClosure()
        return firstChosen ? first : second
    }

    public static func minBy<Element>(
        _ first: Element, _ second: Element, _ compare: (Element, Element) throws(Panic) -> Ordering,
        _ dropValue: (Element) throws(Panic) -> Void
    ) throws(Panic) -> Element {
        try chosen(first, second, dropValue) { () throws(Panic) in try compare(first, second) != .Greater }
    }

    public static func minBy<Element>(
        _ first: Element, _ second: Element, _ compare: (Element, Element) throws(Panic) -> Ordering,
        _ dropValue: ((Element) throws(Panic) -> Void)?,
        _ dropClosure: @escaping () throws(Panic) -> Void
    ) throws(Panic) -> Element {
        if let dropValue {
            return try chosen(first, second, dropValue, dropClosure) {
                () throws(Panic) in try compare(first, second) != .Greater
            }
        }
        let firstChosen = try compare(first, second) != .Greater
        try dropClosure()
        return firstChosen ? first : second
    }

}

/// Rust's defaults of `Ord::max`, `min` and `clamp` of values with glue, `dropValue`: what is not
/// given back is dropped once the choice is made, the last parameter first, and every value as a
/// comparison panics, as Rust drops its parameters in reverse.
extension OrdWitness {
    public static func clampDropping<Glue: DropGlue>(
        _ value: Value, _ low: Value, _ high: Value, _ dropValue: Glue.Type,
        at location: Location
    ) throws(Panic) -> Value where Glue.Value == Value {
        try defaultClampDropping(
            value, low, high, dropValue, at: StdLocations.current.library.ordClampDefault)
    }

    public static func maxDropping<Glue: DropGlue>(
        _ value: Value, _ other: Value, _ dropValue: Glue.Type
    ) throws(Panic) -> Value where Glue.Value == Value {
        try Cmp.chosen(value, other, { (dropped: Value) throws(Panic) in
            try dropValue.drop(dropped)
        }) { () throws(Panic) in
            try Comparing.lt(other, value, at: StdLocations.current.library.ordMaxCompare)
        }
    }

    public static func minDropping<Glue: DropGlue>(
        _ value: Value, _ other: Value, _ dropValue: Glue.Type
    ) throws(Panic) -> Value where Glue.Value == Value {
        try Cmp.chosen(value, other, { (dropped: Value) throws(Panic) in
            try dropValue.drop(dropped)
        }) { () throws(Panic) in
            try !Comparing.lt(other, value, at: StdLocations.current.library.ordMinCompare)
        }
    }

    /// `assert!(min <= max)`, then `self < min` and `self > max`.
    static func defaultClampDropping<Glue: DropGlue>(
        _ value: Value, _ low: Value, _ high: Value, _ dropValue: Glue.Type,
        at location: Location
    ) throws(Panic) -> Value where Glue.Value == Value {
        let dropping = { (dropped: Value) throws(Panic) in try dropValue.drop(dropped) }
        let below: Swift.Bool
        let above: Swift.Bool
        do {
            if !(try Comparing.le(low, high, at: StdLocations.current.library.ordClampBounds)) {
                try Panics.raise("assertion failed: min <= max", at: location)
            }
            below = try Comparing.lt(value, low, at: StdLocations.current.library.ordClampBelow)
            if below {
                above = false
            } else {
                above = try Comparing.gt(value, high, at: StdLocations.current.library.ordClampAbove)
            }
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Panics.dropAll([high, low, value], dropping)
            }
            throw panic
        }
        if below {
            try Panics.dropAll([high, value], dropping)
            return low
        }
        if above {
            try Panics.dropAll([low, value], dropping)
            return high
        }
        try Panics.dropAll([high, low], dropping)
        return value
    }
}

/// What a primitive's own `clamp` panics with where its bounds are reversed:
/// `min > max. min = {min:?}, max = {max:?}`.
func boundsReversed<Shown: DebugWitness>(
    _ low: Shown.Value, _ high: Shown.Value, _ shown: Shown.Type
) -> Arguments {
    let placeholder = { (argument: Int) in
        Piece.placeholder(
            Placeholder(
                argument: argument, fill: " ", align: nil, signPlus: false, signMinus: false,
                alternate: false, zeroPad: false, debugHex: nil, width: nil, precision: nil))
    }
    return Arguments(
        [.literal("min > max. min = "), placeholder(0), .literal(", max = "), placeholder(1)],
        [
            Argument { (formatter: Formatter) throws(Panic) in try Shown.fmt(low, formatter) },
            Argument { (formatter: Formatter) throws(Panic) in try Shown.fmt(high, formatter) },
        ])
}

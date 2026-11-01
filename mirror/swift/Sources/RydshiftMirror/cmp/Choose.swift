/// `cmp::max_by`, `min_by`, `max_by_key` and `min_by_key`: which of two values a comparison or
/// a key chooses, as Rust's choose, the second's key made first.
public enum Cmp {
    public static func maxBy<T>(_ first: T, _ second: T, _ compare: (T, T) throws(Panic) -> Ordering)
        throws(Panic) -> T
    {
        try compare(first, second) == .Greater ? first : second
    }

    public static func minBy<T>(_ first: T, _ second: T, _ compare: (T, T) throws(Panic) -> Ordering)
        throws(Panic) -> T
    {
        try compare(first, second) != .Greater ? first : second
    }

    /// `if f(&v2) < f(&v1) { v1 } else { v2 }`, `<` the keys' `PartialOrd::lt`.
    public static func maxByKey<T, K, Ordered: PartialOrdWitness>(
        _ first: T, _ second: T, _ key: (T) throws(Panic) -> K, _ ordering: Ordered.Type
    ) throws(Panic) -> T where Ordered.Value == K, Ordered.Other == K {
        let later = try key(second)
        return try Ordered.lt(later, try key(first)) ? first : second
    }

    /// `if f(&v2) < f(&v1) { v2 } else { v1 }`.
    public static func minByKey<T, K, Ordered: PartialOrdWitness>(
        _ first: T, _ second: T, _ key: (T) throws(Panic) -> K, _ ordering: Ordered.Type
    ) throws(Panic) -> T where Ordered.Value == K, Ordered.Other == K {
        let later = try key(second)
        return try Ordered.lt(later, try key(first)) ? second : first
    }
}

/// The same of values with glue, `dropValue`: the one not chosen is dropped once the choice is
/// made, and both, the second first, as a comparison or a key panics, as Rust drops its
/// parameters in reverse.
extension Cmp {
    /// `chosen` asked which of `first` and `second` to give, the other dropped.
    static func chosen<T>(
        _ first: T, _ second: T, _ dropValue: (T) throws(Panic) -> Void,
        _ chooses: () throws(Panic) -> Swift.Bool
    ) throws(Panic) -> T {
        let firstChosen: Swift.Bool
        do {
            firstChosen = try chooses()
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Panics.dropAll([second, first], dropValue)
            }
            throw panic
        }
        try dropValue(firstChosen ? second : first)
        return firstChosen ? first : second
    }

    public static func maxBy<T>(
        _ first: T, _ second: T, _ compare: (T, T) throws(Panic) -> Ordering,
        _ dropValue: (T) throws(Panic) -> Void
    ) throws(Panic) -> T {
        try chosen(first, second, dropValue) { () throws(Panic) in try compare(first, second) == .Greater }
    }

    public static func minBy<T>(
        _ first: T, _ second: T, _ compare: (T, T) throws(Panic) -> Ordering,
        _ dropValue: (T) throws(Panic) -> Void
    ) throws(Panic) -> T {
        try chosen(first, second, dropValue) { () throws(Panic) in try compare(first, second) != .Greater }
    }

    public static func maxByKey<T, K, Ordered: PartialOrdWitness>(
        _ first: T, _ second: T, _ key: (T) throws(Panic) -> K, _ ordering: Ordered.Type,
        _ dropValue: (T) throws(Panic) -> Void
    ) throws(Panic) -> T where Ordered.Value == K, Ordered.Other == K {
        try chosen(first, second, dropValue) { () throws(Panic) in
            let later = try key(second)
            return try Ordered.lt(later, try key(first))
        }
    }

    public static func minByKey<T, K, Ordered: PartialOrdWitness>(
        _ first: T, _ second: T, _ key: (T) throws(Panic) -> K, _ ordering: Ordered.Type,
        _ dropValue: (T) throws(Panic) -> Void
    ) throws(Panic) -> T where Ordered.Value == K, Ordered.Other == K {
        try chosen(first, second, dropValue) { () throws(Panic) in
            let later = try key(second)
            return try !Ordered.lt(later, try key(first))
        }
    }
}

/// Rust's defaults of `Ord::max`, `min` and `clamp` of values with glue, `dropValue`: what is not
/// given back is dropped once the choice is made, the last parameter first, and every value as a
/// comparison panics, as Rust drops its parameters in reverse.
extension OrdWitness {
    public static func maxDropping<Glue: DropGlue>(
        _ value: Value, _ other: Value, _ dropValue: Glue.Type
    ) throws(Panic) -> Value where Glue.Value == Value {
        try Cmp.chosen(value, other, { (dropped: Value) throws(Panic) in
            try dropValue.drop(dropped)
        }) { () throws(Panic) in try Comparing.lt(other, value) }
    }

    public static func minDropping<Glue: DropGlue>(
        _ value: Value, _ other: Value, _ dropValue: Glue.Type
    ) throws(Panic) -> Value where Glue.Value == Value {
        try Cmp.chosen(value, other, { (dropped: Value) throws(Panic) in
            try dropValue.drop(dropped)
        }) { () throws(Panic) in try !Comparing.lt(other, value) }
    }

    /// `assert!(min <= max)`, then `self < min` and `self > max`.
    public static func clampDropping<Glue: DropGlue>(
        _ value: Value, _ low: Value, _ high: Value, _ dropValue: Glue.Type
    ) throws(Panic) -> Value where Glue.Value == Value {
        let dropping = { (dropped: Value) throws(Panic) in try dropValue.drop(dropped) }
        let below: Swift.Bool
        let above: Swift.Bool
        do {
            if !(try Comparing.le(low, high)) { try Panics.raise("assertion failed: min <= max") }
            below = try Comparing.lt(value, low)
            if below {
                above = false
            } else {
                above = try Comparing.gt(value, high)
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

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

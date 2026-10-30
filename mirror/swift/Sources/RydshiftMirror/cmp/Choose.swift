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

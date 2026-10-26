extension Panics {
    /// Drops each of `values` in order with `glue`, as a slice's elements are dropped: after
    /// one panics, the rest are dropped as the panic unwinds, and the panic goes on.
    public static func dropAll<T>(_ values: [T], _ glue: (T) throws(Panic) -> Void) throws(Panic) {
        for (index, value) in values.enumerated() {
            do {
                try glue(value)
            } catch let panic {
                unwinding(panic) { () throws(Panic) in
                    for rest in values.dropFirst(index + 1) { try glue(rest) }
                }
                throw panic
            }
        }
    }
}

/// The flags of locals that may move out before their scope ends.
public enum Live {
    /// Whether a local still holds its value, read where Swift's diagnostics cannot fold it: a
    /// drop a move left unreachable on one path is still reached on another.
    @inlinable
    public static func holds(_ flag: Swift.Bool) -> Swift.Bool {
        flag
    }
}

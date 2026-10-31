/// What generated code makes, on the main actor, of what a conformance that may be isolated
/// gives in generic code: Swift holds a value given that way apart from the caller's, though the
/// program's one thread made both, and holds what a closure gives as the caller's own.
public enum Fresh {
    @inlinable
    public static func made<Made>(_ body: () throws(Panic) -> Made) throws(Panic) -> Made {
        try body()
    }
}

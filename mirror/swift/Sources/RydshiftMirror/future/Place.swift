/// A saved place in an async state machine. Its stable identity lets a closure name a field of
/// the machine while polls replace the value held at that place.
public final class Place<Value> {
    public var value: Value

    public init(_ value: Value) {
        self.value = value
    }
}

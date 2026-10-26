/// A tuple of one field, which Swift has no tuple for.
public struct Tuple1<T> {
    public var _0: T

    public init(_ value: T) {
        _0 = value
    }
}

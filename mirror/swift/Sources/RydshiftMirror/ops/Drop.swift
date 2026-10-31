/// The drop glue of `Value` as a type: what a witness generic at a type parameter whose values it
/// drops is handed, where a generic function is handed a function that drops one.
public protocol DropGlue {
    associatedtype Value
    static func drop(_ value: Value) throws(Panic)
}

/// The glue of a type whose values run none.
public enum NoGlue<Value>: DropGlue {
    public static func drop(_ value: Value) throws(Panic) {}
}

/// A function wrapped so Swift fixes its variadic calling convention before its representation
/// is inspected.
private struct AddressedFunction<each Argument, Output> {
    let function: (repeat each Argument) throws(Panic) -> Output

    /// The closure's context, which its copies share, or the code of a function that captures
    /// nothing and has none, which is never zero, as a Rust function pointer is not.
    var address: Swift.UInt {
        let (code, context) = Swift.unsafeBitCast(self, to: (Swift.UInt, Swift.UInt).self)
        return context == 0 ? code : context
    }
}

/// Operations that replace values held in Swift places.
public enum Memory {
    /// A stable address word for a Rust function-pointer-to-integer cast.
    public static func functionAddress<each Argument, Output>(
        _ function: @escaping (repeat each Argument) throws(Panic) -> Output
    ) -> Swift.UInt {
        AddressedFunction(function: function).address
    }

    @inlinable
    public static func swap<T>(_ left: inout T, _ right: inout T) {
        Swift.swap(&left, &right)
    }

    @inlinable
    public static func replace<T>(_ place: inout T, _ replacement: T) -> T {
        let old = place
        place = replacement
        return old
    }

    @inlinable
    public static func take<T, Made: DefaultWitness>(
        _ place: inout T, _ making: Made.Type
    ) throws(Panic) -> T where Made.Value == T {
        replace(&place, try Made.default())
    }
}

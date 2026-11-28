/// Operations that replace values held in Swift places.
public enum Memory {
    /// The address word of the function `holder` holds alone, in a field of its function type, as
    /// the code that has it does: the closure's context, which its copies share, or the code of a
    /// function that captures nothing and has none, which is never zero, as a Rust function pointer
    /// is not. Handed to generic code bare, the function would be wrapped anew in a thunk.
    public static func address<Holder>(of holder: Holder) -> Swift.UInt {
        let (code, context) = Swift.unsafeBitCast(holder, to: (Swift.UInt, Swift.UInt).self)
        return context == 0 ? code : context
    }

    /// The address of `object`, a closure the runtime holds as an `Owning`.
    public static func objectAddress(of object: AnyObject) -> Swift.UInt {
        Swift.UInt(bitPattern: ObjectIdentifier(object))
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

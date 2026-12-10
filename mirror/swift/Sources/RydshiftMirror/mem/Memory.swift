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
    public static func swap<Element>(_ left: inout Element, _ right: inout Element) {
        Swift.swap(&left, &right)
    }

    @inlinable
    public static func replace<Element>(_ place: inout Element, _ replacement: Element) -> Element {
        let old = place
        place = replacement
        return old
    }

    @inlinable
    public static func take<Element, Made: DefaultWitness>(
        _ place: inout Element, _ making: Made.Type
    ) throws(Panic) -> Element where Made.Value == Element {
        replace(&place, try Made.default())
    }
}

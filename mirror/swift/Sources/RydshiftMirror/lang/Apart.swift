/// The field of a struct that holds a value of the struct's own type, through what Rust holds by a
/// reference: in an object, as a struct cannot hold itself. It names no type, which would be one
/// of the struct's own again.
public struct Apart {
    private let object: AnyObject

    public init<Held>(_ value: Held) {
        object = ApartValue(value)
    }

    /// The value, of the one type the field has.
    public func held<Held>(_: Held.Type) -> Held {
        unsafeDowncast(object, to: ApartValue<Held>.self).value
    }
}

private final class ApartValue<Held> {
    let value: Held

    init(_ value: Held) {
        self.value = value
    }
}

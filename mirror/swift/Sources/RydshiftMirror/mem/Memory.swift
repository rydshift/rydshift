/// Operations that replace values held in Swift places.
public enum Memory {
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

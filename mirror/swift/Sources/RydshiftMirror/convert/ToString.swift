/// `ToString` of `Value`: the value written as text.
public protocol ToStringWitness {
    associatedtype Value
    static func toString(_ value: Value) throws(Panic) -> RustString
}

/// `impl<T: Display + ?Sized> ToString for T`: the text `Shown`'s `fmt` writes, which panics where
/// it returns an error. The standard library's specializations of it write the same text.
public enum Displayed<Shown: DisplayWitness>: ToStringWitness {
    public typealias Value = Shown.Value

    public static func toString(_ value: Shown.Value) throws(Panic) -> RustString {
        try RustString.displayed(value, Shown.self)
    }
}

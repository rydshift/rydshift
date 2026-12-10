/// `cell::UnsafeCell<T>`, which is the value it holds: only a raw pointer, and so an island,
/// changes it through a shared reference.
public enum UnsafeCell<Element> {
    /// As Rust's writes it: the struct's name and that its fields are not shown.
    public enum Debug: DebugWitness {
        public typealias Value = Element

        public static func fmt(_ value: Element, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str("UnsafeCell { .. }"))
        }
    }
}

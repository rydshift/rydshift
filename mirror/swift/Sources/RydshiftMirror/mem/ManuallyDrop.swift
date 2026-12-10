/// `mem::ManuallyDrop<T>`, which is the value it holds: nothing runs its glue.
public enum ManuallyDrop<Element> {
    /// As its derive writes it: a struct of the value.
    public enum Debug<Inner: DebugWitness>: DebugWitness where Inner.Value == Element {
        public typealias Value = Element

        public static func fmt(_ value: Element, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("ManuallyDrop"),
                [
                    (Str("value"), DynDebug { (inner: Formatter) throws(Panic) in try Inner.fmt(value, inner) })
                ])
        }
    }
}

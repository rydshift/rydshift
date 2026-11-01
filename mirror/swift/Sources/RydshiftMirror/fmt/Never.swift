/// `Debug` and `Display` of `!` and of `Infallible`, which Swift holds as `Never`: no value has
/// either, so neither is ever asked to write one.
extension Never {
    public enum Debug: DebugWitness {
        public typealias Value = Never

        public static func fmt(_ value: Never, _ formatter: Formatter) throws(Panic) -> FmtResult {}
    }

    public enum Display: DisplayWitness {
        public typealias Value = Never

        public static func fmt(_ value: Never, _ formatter: Formatter) throws(Panic) -> FmtResult {}
    }
}

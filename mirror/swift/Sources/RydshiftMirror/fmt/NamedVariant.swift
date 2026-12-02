/// An enum the runtime holds as its variant's name: a `Delimiter`, a `Spacing`, an `FpCategory`.
public enum NamedVariant {
    /// The derived `Debug` of a variant with no fields, which writes its name by `write_str`.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: Swift.String, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str(bytes: Array(value.utf8)[...]))
        }
    }
}

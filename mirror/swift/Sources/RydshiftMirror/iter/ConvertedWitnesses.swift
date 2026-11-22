// What a crossed object's original is handed for a bound of its method's own on a type the caller
// holds otherwise, at the form the original holds it: the caller's impl, reached through what the
// code handing a view registered of the two forms, each way.

/// `Clone` of a `Value`, a form of a type the caller holds otherwise: a clone, by `SourceClone`,
/// the caller's impl, of the value as the caller holds it, crossed back.
public enum ConvertedClone<SourceClone: CloneWitness, Value>: CloneWitness {
    public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
        let source = CrossedViews.converted(value, as: SourceClone.Value.self)
        return CrossedViews.converted(try SourceClone.clone(source, at: location), as: Value.self)
    }
}

/// `Debug` of a `Value`, a form of a type the caller holds otherwise: the value as the caller
/// holds it, written by `SourceDebug`, the caller's impl.
public enum ConvertedDebug<SourceDebug: DebugWitness, Value>: DebugWitness {
    public static var isTrustedRandomAccess: Swift.Bool { SourceDebug.isTrustedRandomAccess }

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try SourceDebug.fmt(CrossedViews.converted(value, as: SourceDebug.Value.self), formatter)
    }
}

/// `Default` of a `Value`, a form of a type the caller holds otherwise: what `SourceDefault`,
/// the caller's impl, makes, crossed to it.
public enum ConvertedDefault<SourceDefault: DefaultWitness, Value>: DefaultWitness {
    public static func `default`() throws(Panic) -> Value {
        CrossedViews.converted(try SourceDefault.default(), as: Value.self)
    }
}

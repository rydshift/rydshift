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

/// `ToOwned` of a `Value`, a form of a type the caller holds otherwise that owns itself: what
/// `SourceToOwned`, the caller's impl, owns of the value as the caller holds it, crossed back.
public enum ConvertedToOwned<SourceToOwned: ToOwnedWitness, Value>: ToOwnedWitness {
    public typealias Owned = Value

    public static func toOwned(_ value: Value) throws(Panic) -> Value {
        try toOwned(value, nil)
    }

    public static func toOwned(_ value: Value, _ dropping: ((Value) throws(Panic) -> Void)?) throws(Panic) -> Value {
        let source = CrossedViews.converted(value, as: SourceToOwned.Value.self)
        var crossedDropping: ((SourceToOwned.Owned) throws(Panic) -> Void)? = nil
        if let dropping {
            crossedDropping = { (owned: SourceToOwned.Owned) throws(Panic) -> Void in
                try dropping(CrossedViews.converted(owned, as: Value.self))
            }
        }
        return CrossedViews.converted(try SourceToOwned.toOwned(source, crossedDropping), as: Value.self)
    }

    public static func cloneInto(
        _ value: Value, _ target: MutRef<Value>, _ dropping: ((Value) throws(Panic) -> Void)?
    ) throws(Panic) {
        let place = MutRef<SourceToOwned.Owned>(
            get: { CrossedViews.converted(target.value, as: SourceToOwned.Owned.self) },
            set: { (owned: SourceToOwned.Owned) in target.value = CrossedViews.converted(owned, as: Value.self) })
        var crossedDropping: ((SourceToOwned.Owned) throws(Panic) -> Void)? = nil
        if let dropping {
            crossedDropping = { (owned: SourceToOwned.Owned) throws(Panic) -> Void in
                try dropping(CrossedViews.converted(owned, as: Value.self))
            }
        }
        try SourceToOwned.cloneInto(
            CrossedViews.converted(value, as: SourceToOwned.Value.self), place, crossedDropping)
    }

    public static func borrow(_ owned: Value) throws(Panic) -> Value { owned }
}

/// `Any` of a `Value`, a form of a type the caller holds otherwise: the identity of the caller's
/// type, as `SourceAny`, the caller's impl, gives it.
public enum ConvertedAny<SourceAny: AnyWitness, Value>: AnyWitness {
    public static func typeId() -> TypeId { SourceAny.typeId() }

    public static func typeId(of value: Value) -> TypeId {
        SourceAny.typeId(of: CrossedViews.converted(value, as: SourceAny.Value.self))
    }
}

/// `AsRef<[T]>` of a `Value`, a form of a type the caller holds otherwise: the elements
/// `SourceAsRef`, the caller's impl, views of the value as the caller holds it, each crossed to an
/// `Element` as the code that handed the view registered.
public enum ConvertedAsRef<SourceAsRef: AsRefWitness, Value, Element>: AsRefWitness
where SourceAsRef.Target: Collection {
    public typealias Target = ArraySlice<Element>

    public static func asRef(_ value: Value) throws(Panic) -> ArraySlice<Element> {
        let viewed = try SourceAsRef.asRef(CrossedViews.converted(value, as: SourceAsRef.Value.self))
        return ArraySlice(viewed.map { (element: SourceAsRef.Target.Element) in
            CrossedViews.converted(element, as: Element.self)
        })
    }
}

// `clone_from` of a value with glue, which drops what a clone replaces.

/// `Clone` whose own `clone_from` replaces what it holds in some cases, which it then drops by
/// the glue it is handed.
public protocol ClonesFromDropping: CloneWitness {
    static func cloneFrom(
        _ value: inout Value, _ source: Value, dropping: ((Value) throws(Panic) -> Void)?,
        at location: Location
    ) throws(Panic)
}

/// `Clone` of a type with glue whose own `clone_from` replaces what it holds in some cases.
public enum CloneFromDropping<Inner: ClonesFromDropping, Glue: DropGlue>: CloneWitness
where Glue.Value == Inner.Value {
    public typealias Value = Inner.Value

    public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
        try Inner.clone(value, at: location)
    }

    public static func cloneFrom(_ value: inout Value, _ source: Value, at location: Location) throws(Panic) {
        try Inner.cloneFrom(&value, source, dropping: { (replaced: Value) throws(Panic) in
            try Glue.drop(replaced)
        }, at: location)
    }
}

/// `Clone` of a type with glue whose `clone_from` is the provided one: the clone written over the
/// place, then what the place held dropped.
public enum CloneReplacing<Inner: CloneWitness, Glue: DropGlue>: CloneWitness
where Glue.Value == Inner.Value {
    public typealias Value = Inner.Value

    public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
        try Inner.clone(value, at: location)
    }

    public static func cloneFrom(_ value: inout Value, _ source: Value, at location: Location) throws(Panic) {
        let made = try Inner.clone(source, at: StdLocations.current.library.cloneFromClone)
        let replaced = value
        value = made
        try Glue.drop(replaced)
    }
}

/// `Clone` of a type that derives it around `Inner`, as `Pin` and `ManuallyDrop` do: its
/// `clone_from` the provided one, whatever `Inner`'s is.
public enum CloneProvided<Inner: CloneWitness>: CloneWitness {
    public typealias Value = Inner.Value

    public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
        try Inner.clone(value, at: location)
    }
}

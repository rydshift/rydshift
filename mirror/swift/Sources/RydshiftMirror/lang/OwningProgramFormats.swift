// The formatting traits other than `Debug` of a value of the program's that a function generic
// code holds was made of: each the value's own (`OwningProgram.swift`).

/// The `Display` of the program's value a function generic code holds was made of.
public struct ProgramDisplay<Shown: DisplayWitness, each Argument, Output>: DisplayWitness {
    public typealias Value = Owning<repeat each Argument, Output>

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Shown.fmt(value.programValue(Shown.Value.self), formatter)
    }

    public static func _toString(_ value: Value) throws(Panic) -> RustString {
        try Shown._toString(value.programValue(Shown.Value.self))
    }
}

/// The `Octal` of the program's value a function generic code holds was made of.
public struct ProgramOctal<Shown: OctalWitness, each Argument, Output>: OctalWitness {
    public typealias Value = Owning<repeat each Argument, Output>

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Shown.fmt(value.programValue(Shown.Value.self), formatter)
    }
}

/// The `LowerHex` of the program's value a function generic code holds was made of.
public struct ProgramLowerHex<Shown: LowerHexWitness, each Argument, Output>: LowerHexWitness {
    public typealias Value = Owning<repeat each Argument, Output>

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Shown.fmt(value.programValue(Shown.Value.self), formatter)
    }
}

/// The `UpperHex` of the program's value a function generic code holds was made of.
public struct ProgramUpperHex<Shown: UpperHexWitness, each Argument, Output>: UpperHexWitness {
    public typealias Value = Owning<repeat each Argument, Output>

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Shown.fmt(value.programValue(Shown.Value.self), formatter)
    }
}

/// The `Binary` of the program's value a function generic code holds was made of.
public struct ProgramBinary<Shown: BinaryWitness, each Argument, Output>: BinaryWitness {
    public typealias Value = Owning<repeat each Argument, Output>

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Shown.fmt(value.programValue(Shown.Value.self), formatter)
    }
}

/// The `LowerExp` of the program's value a function generic code holds was made of.
public struct ProgramLowerExp<Shown: LowerExpWitness, each Argument, Output>: LowerExpWitness {
    public typealias Value = Owning<repeat each Argument, Output>

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Shown.fmt(value.programValue(Shown.Value.self), formatter)
    }
}

/// The `UpperExp` of the program's value a function generic code holds was made of.
public struct ProgramUpperExp<Shown: UpperExpWitness, each Argument, Output>: UpperExpWitness {
    public typealias Value = Owning<repeat each Argument, Output>

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Shown.fmt(value.programValue(Shown.Value.self), formatter)
    }
}

/// The `Pointer` of the program's value a function generic code holds was made of.
public struct ProgramPointer<Shown: PointerWitness, each Argument, Output>: PointerWitness {
    public typealias Value = Owning<repeat each Argument, Output>

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Shown.fmt(value.programValue(Shown.Value.self), formatter)
    }
}

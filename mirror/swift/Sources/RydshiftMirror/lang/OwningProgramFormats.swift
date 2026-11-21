// The formatting traits other than `Debug` of a value of the program's that a function generic
// code holds was made of: each the value's own (`OwningProgram.swift`).

/// The `Display` of the program's value a function generic code holds was made of.
public struct ProgramDisplay<Shown: DisplayWitness, Held: ProgramHolder>: DisplayWitness {
    public typealias Value = Held

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Shown.fmt(value.programValue(Shown.Value.self), formatter)
    }

    public static func _toString(_ value: Value) throws(Panic) -> RustString {
        try Shown._toString(value.programValue(Shown.Value.self))
    }
}

/// The `Octal` of the program's value a function generic code holds was made of.
public struct ProgramOctal<Shown: OctalWitness, Held: ProgramHolder>: OctalWitness {
    public typealias Value = Held

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Shown.fmt(value.programValue(Shown.Value.self), formatter)
    }
}

/// The `LowerHex` of the program's value a function generic code holds was made of.
public struct ProgramLowerHex<Shown: LowerHexWitness, Held: ProgramHolder>: LowerHexWitness {
    public typealias Value = Held

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Shown.fmt(value.programValue(Shown.Value.self), formatter)
    }
}

/// The `UpperHex` of the program's value a function generic code holds was made of.
public struct ProgramUpperHex<Shown: UpperHexWitness, Held: ProgramHolder>: UpperHexWitness {
    public typealias Value = Held

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Shown.fmt(value.programValue(Shown.Value.self), formatter)
    }
}

/// The `Binary` of the program's value a function generic code holds was made of.
public struct ProgramBinary<Shown: BinaryWitness, Held: ProgramHolder>: BinaryWitness {
    public typealias Value = Held

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Shown.fmt(value.programValue(Shown.Value.self), formatter)
    }
}

/// The `LowerExp` of the program's value a function generic code holds was made of.
public struct ProgramLowerExp<Shown: LowerExpWitness, Held: ProgramHolder>: LowerExpWitness {
    public typealias Value = Held

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Shown.fmt(value.programValue(Shown.Value.self), formatter)
    }
}

/// The `UpperExp` of the program's value a function generic code holds was made of.
public struct ProgramUpperExp<Shown: UpperExpWitness, Held: ProgramHolder>: UpperExpWitness {
    public typealias Value = Held

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Shown.fmt(value.programValue(Shown.Value.self), formatter)
    }
}

/// The `Pointer` of the program's value a function generic code holds was made of.
public struct ProgramPointer<Shown: PointerWitness, Held: ProgramHolder>: PointerWitness {
    public typealias Value = Held

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Shown.fmt(value.programValue(Shown.Value.self), formatter)
    }
}

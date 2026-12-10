// The operator traits of a value of an associated type generic over parameters of its own, which
// generic code holds as another type than the impl's (`ErasedAssociated.swift`): each forwards
// to the impl's, what it gives read as the enum's `Output`, which the impl's `_dropOutput` drops.

/// `Add<Rhs>` of such a value.
public protocol ErasedAdd: AddWitness {
    static var erased: any AddWitness.Type { get }
}

extension ErasedAdd {
    public static func add(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
        try erasedAdd(erased, value, rhs, location)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try erasedAddDrop(erased, output)
    }
}

func erasedAdd<Witness: AddWitness, Value, Rhs, Output>(
    _ witness: Witness.Type, _ value: Value, _ rhs: Rhs, _ location: Location
) throws(Panic) -> Output {
    castOrAbort(try Witness.add(castOrAbort(value, Witness.Value.self, "Witness.Value"), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs"), at: location), Output.self, "Output")
}

func erasedAddDrop<Witness: AddWitness, Output>(_ witness: Witness.Type, _ output: Output) throws(Panic) {
    try Witness._dropOutput(castOrAbort(output, Witness.Output.self, "Witness.Output"))
}

/// `Sub<Rhs>` of such a value.
public protocol ErasedSub: SubWitness {
    static var erased: any SubWitness.Type { get }
}

extension ErasedSub {
    public static func sub(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
        try erasedSub(erased, value, rhs, location)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try erasedSubDrop(erased, output)
    }
}

func erasedSub<Witness: SubWitness, Value, Rhs, Output>(
    _ witness: Witness.Type, _ value: Value, _ rhs: Rhs, _ location: Location
) throws(Panic) -> Output {
    castOrAbort(try Witness.sub(castOrAbort(value, Witness.Value.self, "Witness.Value"), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs"), at: location), Output.self, "Output")
}

func erasedSubDrop<Witness: SubWitness, Output>(_ witness: Witness.Type, _ output: Output) throws(Panic) {
    try Witness._dropOutput(castOrAbort(output, Witness.Output.self, "Witness.Output"))
}

/// `Mul<Rhs>` of such a value.
public protocol ErasedMul: MulWitness {
    static var erased: any MulWitness.Type { get }
}

extension ErasedMul {
    public static func mul(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
        try erasedMul(erased, value, rhs, location)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try erasedMulDrop(erased, output)
    }
}

func erasedMul<Witness: MulWitness, Value, Rhs, Output>(
    _ witness: Witness.Type, _ value: Value, _ rhs: Rhs, _ location: Location
) throws(Panic) -> Output {
    castOrAbort(try Witness.mul(castOrAbort(value, Witness.Value.self, "Witness.Value"), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs"), at: location), Output.self, "Output")
}

func erasedMulDrop<Witness: MulWitness, Output>(_ witness: Witness.Type, _ output: Output) throws(Panic) {
    try Witness._dropOutput(castOrAbort(output, Witness.Output.self, "Witness.Output"))
}

/// `Div<Rhs>` of such a value.
public protocol ErasedDiv: DivWitness {
    static var erased: any DivWitness.Type { get }
}

extension ErasedDiv {
    public static func div(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
        try erasedDiv(erased, value, rhs, location)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try erasedDivDrop(erased, output)
    }
}

func erasedDiv<Witness: DivWitness, Value, Rhs, Output>(
    _ witness: Witness.Type, _ value: Value, _ rhs: Rhs, _ location: Location
) throws(Panic) -> Output {
    castOrAbort(try Witness.div(castOrAbort(value, Witness.Value.self, "Witness.Value"), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs"), at: location), Output.self, "Output")
}

func erasedDivDrop<Witness: DivWitness, Output>(_ witness: Witness.Type, _ output: Output) throws(Panic) {
    try Witness._dropOutput(castOrAbort(output, Witness.Output.self, "Witness.Output"))
}

/// `Rem<Rhs>` of such a value.
public protocol ErasedRem: RemWitness {
    static var erased: any RemWitness.Type { get }
}

extension ErasedRem {
    public static func rem(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
        try erasedRem(erased, value, rhs, location)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try erasedRemDrop(erased, output)
    }
}

func erasedRem<Witness: RemWitness, Value, Rhs, Output>(
    _ witness: Witness.Type, _ value: Value, _ rhs: Rhs, _ location: Location
) throws(Panic) -> Output {
    castOrAbort(try Witness.rem(castOrAbort(value, Witness.Value.self, "Witness.Value"), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs"), at: location), Output.self, "Output")
}

func erasedRemDrop<Witness: RemWitness, Output>(_ witness: Witness.Type, _ output: Output) throws(Panic) {
    try Witness._dropOutput(castOrAbort(output, Witness.Output.self, "Witness.Output"))
}

/// `BitAnd<Rhs>` of such a value.
public protocol ErasedBitAnd: BitAndWitness {
    static var erased: any BitAndWitness.Type { get }
}

extension ErasedBitAnd {
    public static func bitand(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output {
        try erasedBitAnd(erased, value, rhs)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try erasedBitAndDrop(erased, output)
    }
}

func erasedBitAnd<Witness: BitAndWitness, Value, Rhs, Output>(
    _ witness: Witness.Type, _ value: Value, _ rhs: Rhs
) throws(Panic) -> Output {
    castOrAbort(try Witness.bitand(castOrAbort(value, Witness.Value.self, "Witness.Value"), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs")), Output.self, "Output")
}

func erasedBitAndDrop<Witness: BitAndWitness, Output>(_ witness: Witness.Type, _ output: Output) throws(Panic) {
    try Witness._dropOutput(castOrAbort(output, Witness.Output.self, "Witness.Output"))
}

/// `BitOr<Rhs>` of such a value.
public protocol ErasedBitOr: BitOrWitness {
    static var erased: any BitOrWitness.Type { get }
}

extension ErasedBitOr {
    public static func bitor(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output {
        try erasedBitOr(erased, value, rhs)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try erasedBitOrDrop(erased, output)
    }
}

func erasedBitOr<Witness: BitOrWitness, Value, Rhs, Output>(
    _ witness: Witness.Type, _ value: Value, _ rhs: Rhs
) throws(Panic) -> Output {
    castOrAbort(try Witness.bitor(castOrAbort(value, Witness.Value.self, "Witness.Value"), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs")), Output.self, "Output")
}

func erasedBitOrDrop<Witness: BitOrWitness, Output>(_ witness: Witness.Type, _ output: Output) throws(Panic) {
    try Witness._dropOutput(castOrAbort(output, Witness.Output.self, "Witness.Output"))
}

/// `BitXor<Rhs>` of such a value.
public protocol ErasedBitXor: BitXorWitness {
    static var erased: any BitXorWitness.Type { get }
}

extension ErasedBitXor {
    public static func bitxor(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output {
        try erasedBitXor(erased, value, rhs)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try erasedBitXorDrop(erased, output)
    }
}

func erasedBitXor<Witness: BitXorWitness, Value, Rhs, Output>(
    _ witness: Witness.Type, _ value: Value, _ rhs: Rhs
) throws(Panic) -> Output {
    castOrAbort(try Witness.bitxor(castOrAbort(value, Witness.Value.self, "Witness.Value"), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs")), Output.self, "Output")
}

func erasedBitXorDrop<Witness: BitXorWitness, Output>(_ witness: Witness.Type, _ output: Output) throws(Panic) {
    try Witness._dropOutput(castOrAbort(output, Witness.Output.self, "Witness.Output"))
}

/// `Shl<Rhs>` of such a value.
public protocol ErasedShl: ShlWitness {
    static var erased: any ShlWitness.Type { get }
}

extension ErasedShl {
    public static func shl(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
        try erasedShl(erased, value, rhs, location)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try erasedShlDrop(erased, output)
    }
}

func erasedShl<Witness: ShlWitness, Value, Rhs, Output>(
    _ witness: Witness.Type, _ value: Value, _ rhs: Rhs, _ location: Location
) throws(Panic) -> Output {
    castOrAbort(try Witness.shl(castOrAbort(value, Witness.Value.self, "Witness.Value"), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs"), at: location), Output.self, "Output")
}

func erasedShlDrop<Witness: ShlWitness, Output>(_ witness: Witness.Type, _ output: Output) throws(Panic) {
    try Witness._dropOutput(castOrAbort(output, Witness.Output.self, "Witness.Output"))
}

/// `Shr<Rhs>` of such a value.
public protocol ErasedShr: ShrWitness {
    static var erased: any ShrWitness.Type { get }
}

extension ErasedShr {
    public static func shr(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
        try erasedShr(erased, value, rhs, location)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try erasedShrDrop(erased, output)
    }
}

func erasedShr<Witness: ShrWitness, Value, Rhs, Output>(
    _ witness: Witness.Type, _ value: Value, _ rhs: Rhs, _ location: Location
) throws(Panic) -> Output {
    castOrAbort(try Witness.shr(castOrAbort(value, Witness.Value.self, "Witness.Value"), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs"), at: location), Output.self, "Output")
}

func erasedShrDrop<Witness: ShrWitness, Output>(_ witness: Witness.Type, _ output: Output) throws(Panic) {
    try Witness._dropOutput(castOrAbort(output, Witness.Output.self, "Witness.Output"))
}

/// `Neg` of such a value.
public protocol ErasedNeg: NegWitness {
    static var erased: any NegWitness.Type { get }
}

extension ErasedNeg {
    public static func neg(_ value: Value, at location: Location) throws(Panic) -> Output {
        try erasedNeg(erased, value, location)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try erasedNegDrop(erased, output)
    }
}

func erasedNeg<Witness: NegWitness, Value, Output>(
    _ witness: Witness.Type, _ value: Value, _ location: Location
) throws(Panic) -> Output {
    castOrAbort(try Witness.neg(castOrAbort(value, Witness.Value.self, "Witness.Value"), at: location), Output.self, "Output")
}

func erasedNegDrop<Witness: NegWitness, Output>(_ witness: Witness.Type, _ output: Output) throws(Panic) {
    try Witness._dropOutput(castOrAbort(output, Witness.Output.self, "Witness.Output"))
}

/// `Not` of such a value.
public protocol ErasedNot: NotWitness {
    static var erased: any NotWitness.Type { get }
}

extension ErasedNot {
    public static func not(_ value: Value) throws(Panic) -> Output {
        try erasedNot(erased, value)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try erasedNotDrop(erased, output)
    }
}

func erasedNot<Witness: NotWitness, Value, Output>(
    _ witness: Witness.Type, _ value: Value
) throws(Panic) -> Output {
    castOrAbort(try Witness.not(castOrAbort(value, Witness.Value.self, "Witness.Value")), Output.self, "Output")
}

func erasedNotDrop<Witness: NotWitness, Output>(_ witness: Witness.Type, _ output: Output) throws(Panic) {
    try Witness._dropOutput(castOrAbort(output, Witness.Output.self, "Witness.Output"))
}

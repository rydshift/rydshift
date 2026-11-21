// The operator traits of a value of the program's that a function generic code holds was made
// of: each the value's own impl, of the value read through the holder, and an assigning one
// changing the place it holds it in. What else an operator takes and what it gives is the type
// its impl names, or a value of the program's type, which generic code holds as the function
// too, each by its side (`ProgramSide`, `ProgramHolder.swift`).

/// The `Add` of the program's value a function generic code holds was made of.
public struct ProgramAdd<Own: AddWitness, Held: ProgramHolder, RhsSide: ProgramSide, OutputSide: ProgramSide>: AddWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs, OutputSide.Holder == Held, OutputSide.Own == Own.Output
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen
    public typealias Output = OutputSide.Seen

    public static func add(_ value: Held, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
        OutputSide.seen(try Own.add(value.programValue(Own.Value.self), RhsSide.own(rhs), at: location), from: value)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try Own._dropOutput(OutputSide.own(output))
    }
}

/// The `Sub` of the program's value a function generic code holds was made of.
public struct ProgramSub<Own: SubWitness, Held: ProgramHolder, RhsSide: ProgramSide, OutputSide: ProgramSide>: SubWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs, OutputSide.Holder == Held, OutputSide.Own == Own.Output
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen
    public typealias Output = OutputSide.Seen

    public static func sub(_ value: Held, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
        OutputSide.seen(try Own.sub(value.programValue(Own.Value.self), RhsSide.own(rhs), at: location), from: value)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try Own._dropOutput(OutputSide.own(output))
    }
}

/// The `Mul` of the program's value a function generic code holds was made of.
public struct ProgramMul<Own: MulWitness, Held: ProgramHolder, RhsSide: ProgramSide, OutputSide: ProgramSide>: MulWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs, OutputSide.Holder == Held, OutputSide.Own == Own.Output
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen
    public typealias Output = OutputSide.Seen

    public static func mul(_ value: Held, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
        OutputSide.seen(try Own.mul(value.programValue(Own.Value.self), RhsSide.own(rhs), at: location), from: value)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try Own._dropOutput(OutputSide.own(output))
    }
}

/// The `Div` of the program's value a function generic code holds was made of.
public struct ProgramDiv<Own: DivWitness, Held: ProgramHolder, RhsSide: ProgramSide, OutputSide: ProgramSide>: DivWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs, OutputSide.Holder == Held, OutputSide.Own == Own.Output
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen
    public typealias Output = OutputSide.Seen

    public static func div(_ value: Held, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
        OutputSide.seen(try Own.div(value.programValue(Own.Value.self), RhsSide.own(rhs), at: location), from: value)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try Own._dropOutput(OutputSide.own(output))
    }
}

/// The `Rem` of the program's value a function generic code holds was made of.
public struct ProgramRem<Own: RemWitness, Held: ProgramHolder, RhsSide: ProgramSide, OutputSide: ProgramSide>: RemWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs, OutputSide.Holder == Held, OutputSide.Own == Own.Output
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen
    public typealias Output = OutputSide.Seen

    public static func rem(_ value: Held, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
        OutputSide.seen(try Own.rem(value.programValue(Own.Value.self), RhsSide.own(rhs), at: location), from: value)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try Own._dropOutput(OutputSide.own(output))
    }
}

/// The `BitAnd` of the program's value a function generic code holds was made of.
public struct ProgramBitAnd<Own: BitAndWitness, Held: ProgramHolder, RhsSide: ProgramSide, OutputSide: ProgramSide>: BitAndWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs, OutputSide.Holder == Held, OutputSide.Own == Own.Output
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen
    public typealias Output = OutputSide.Seen

    public static func bitand(_ value: Held, _ rhs: Rhs) throws(Panic) -> Output {
        OutputSide.seen(try Own.bitand(value.programValue(Own.Value.self), RhsSide.own(rhs)), from: value)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try Own._dropOutput(OutputSide.own(output))
    }
}

/// The `BitOr` of the program's value a function generic code holds was made of.
public struct ProgramBitOr<Own: BitOrWitness, Held: ProgramHolder, RhsSide: ProgramSide, OutputSide: ProgramSide>: BitOrWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs, OutputSide.Holder == Held, OutputSide.Own == Own.Output
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen
    public typealias Output = OutputSide.Seen

    public static func bitor(_ value: Held, _ rhs: Rhs) throws(Panic) -> Output {
        OutputSide.seen(try Own.bitor(value.programValue(Own.Value.self), RhsSide.own(rhs)), from: value)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try Own._dropOutput(OutputSide.own(output))
    }
}

/// The `BitXor` of the program's value a function generic code holds was made of.
public struct ProgramBitXor<Own: BitXorWitness, Held: ProgramHolder, RhsSide: ProgramSide, OutputSide: ProgramSide>: BitXorWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs, OutputSide.Holder == Held, OutputSide.Own == Own.Output
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen
    public typealias Output = OutputSide.Seen

    public static func bitxor(_ value: Held, _ rhs: Rhs) throws(Panic) -> Output {
        OutputSide.seen(try Own.bitxor(value.programValue(Own.Value.self), RhsSide.own(rhs)), from: value)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try Own._dropOutput(OutputSide.own(output))
    }
}

/// The `Shl` of the program's value a function generic code holds was made of.
public struct ProgramShl<Own: ShlWitness, Held: ProgramHolder, RhsSide: ProgramSide, OutputSide: ProgramSide>: ShlWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs, OutputSide.Holder == Held, OutputSide.Own == Own.Output
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen
    public typealias Output = OutputSide.Seen

    public static func shl(_ value: Held, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
        OutputSide.seen(try Own.shl(value.programValue(Own.Value.self), RhsSide.own(rhs), at: location), from: value)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try Own._dropOutput(OutputSide.own(output))
    }
}

/// The `Shr` of the program's value a function generic code holds was made of.
public struct ProgramShr<Own: ShrWitness, Held: ProgramHolder, RhsSide: ProgramSide, OutputSide: ProgramSide>: ShrWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs, OutputSide.Holder == Held, OutputSide.Own == Own.Output
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen
    public typealias Output = OutputSide.Seen

    public static func shr(_ value: Held, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
        OutputSide.seen(try Own.shr(value.programValue(Own.Value.self), RhsSide.own(rhs), at: location), from: value)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try Own._dropOutput(OutputSide.own(output))
    }
}

/// The `AddAssign` of the program's value a function generic code holds was made of.
public struct ProgramAddAssign<Own: AddAssignWitness, Held: ProgramHolder, RhsSide: ProgramSide>: AddAssignWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen

    public static func addAssign(_ target: MutRef<Held>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try Own.addAssign(target.value.programPlace(Own.Value.self), RhsSide.own(rhs), at: location)
    }
}

/// The `SubAssign` of the program's value a function generic code holds was made of.
public struct ProgramSubAssign<Own: SubAssignWitness, Held: ProgramHolder, RhsSide: ProgramSide>: SubAssignWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen

    public static func subAssign(_ target: MutRef<Held>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try Own.subAssign(target.value.programPlace(Own.Value.self), RhsSide.own(rhs), at: location)
    }
}

/// The `MulAssign` of the program's value a function generic code holds was made of.
public struct ProgramMulAssign<Own: MulAssignWitness, Held: ProgramHolder, RhsSide: ProgramSide>: MulAssignWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen

    public static func mulAssign(_ target: MutRef<Held>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try Own.mulAssign(target.value.programPlace(Own.Value.self), RhsSide.own(rhs), at: location)
    }
}

/// The `DivAssign` of the program's value a function generic code holds was made of.
public struct ProgramDivAssign<Own: DivAssignWitness, Held: ProgramHolder, RhsSide: ProgramSide>: DivAssignWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen

    public static func divAssign(_ target: MutRef<Held>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try Own.divAssign(target.value.programPlace(Own.Value.self), RhsSide.own(rhs), at: location)
    }
}

/// The `RemAssign` of the program's value a function generic code holds was made of.
public struct ProgramRemAssign<Own: RemAssignWitness, Held: ProgramHolder, RhsSide: ProgramSide>: RemAssignWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen

    public static func remAssign(_ target: MutRef<Held>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try Own.remAssign(target.value.programPlace(Own.Value.self), RhsSide.own(rhs), at: location)
    }
}

/// The `BitAndAssign` of the program's value a function generic code holds was made of.
public struct ProgramBitAndAssign<Own: BitAndAssignWitness, Held: ProgramHolder, RhsSide: ProgramSide>: BitAndAssignWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen

    public static func bitandAssign(_ target: MutRef<Held>, _ rhs: Rhs) throws(Panic) {
        try Own.bitandAssign(target.value.programPlace(Own.Value.self), RhsSide.own(rhs))
    }
}

/// The `BitOrAssign` of the program's value a function generic code holds was made of.
public struct ProgramBitOrAssign<Own: BitOrAssignWitness, Held: ProgramHolder, RhsSide: ProgramSide>: BitOrAssignWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen

    public static func bitorAssign(_ target: MutRef<Held>, _ rhs: Rhs) throws(Panic) {
        try Own.bitorAssign(target.value.programPlace(Own.Value.self), RhsSide.own(rhs))
    }
}

/// The `BitXorAssign` of the program's value a function generic code holds was made of.
public struct ProgramBitXorAssign<Own: BitXorAssignWitness, Held: ProgramHolder, RhsSide: ProgramSide>: BitXorAssignWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen

    public static func bitxorAssign(_ target: MutRef<Held>, _ rhs: Rhs) throws(Panic) {
        try Own.bitxorAssign(target.value.programPlace(Own.Value.self), RhsSide.own(rhs))
    }
}

/// The `ShlAssign` of the program's value a function generic code holds was made of.
public struct ProgramShlAssign<Own: ShlAssignWitness, Held: ProgramHolder, RhsSide: ProgramSide>: ShlAssignWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen

    public static func shlAssign(_ target: MutRef<Held>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try Own.shlAssign(target.value.programPlace(Own.Value.self), RhsSide.own(rhs), at: location)
    }
}

/// The `ShrAssign` of the program's value a function generic code holds was made of.
public struct ProgramShrAssign<Own: ShrAssignWitness, Held: ProgramHolder, RhsSide: ProgramSide>: ShrAssignWitness
    where RhsSide.Holder == Held, RhsSide.Own == Own.Rhs
{
    public typealias Value = Held
    public typealias Rhs = RhsSide.Seen

    public static func shrAssign(_ target: MutRef<Held>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try Own.shrAssign(target.value.programPlace(Own.Value.self), RhsSide.own(rhs), at: location)
    }
}

/// The `Neg` of the program's value a function generic code holds was made of.
public struct ProgramNeg<Own: NegWitness, Held: ProgramHolder, OutputSide: ProgramSide>: NegWitness
    where OutputSide.Holder == Held, OutputSide.Own == Own.Output
{
    public typealias Value = Held
    public typealias Output = OutputSide.Seen

    public static func neg(_ value: Held, at location: Location) throws(Panic) -> Output {
        OutputSide.seen(try Own.neg(value.programValue(Own.Value.self), at: location), from: value)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try Own._dropOutput(OutputSide.own(output))
    }
}

/// The `Not` of the program's value a function generic code holds was made of.
public struct ProgramNot<Own: NotWitness, Held: ProgramHolder, OutputSide: ProgramSide>: NotWitness
    where OutputSide.Holder == Held, OutputSide.Own == Own.Output
{
    public typealias Value = Held
    public typealias Output = OutputSide.Seen

    public static func not(_ value: Held) throws(Panic) -> Output {
        OutputSide.seen(try Own.not(value.programValue(Own.Value.self)), from: value)
    }

    public static func _dropOutput(_ output: Output) throws(Panic) {
        try Own._dropOutput(OutputSide.own(output))
    }
}

// The traits of a value of the program's that a function generic code holds was made of that a
// future, an owned form, or a `?` reads: each the value's own impl, read through what holds it,
// and what makes a new value the function made of it by a maker (`ProgramHolder.swift`,
// `OwningProgramMade.swift`).

/// The `Future` of the program's value a function generic code holds was made of: each poll of the
/// place the function holds it in.
public struct ProgramFuture<Own: FutureWitness, Held: ProgramHolder>: FutureWitness {
    public typealias Value = Held
    public typealias Output = Own.Output

    public static func poll(_ future: MutRef<Held>, _ context: Context) throws(Panic) -> Poll<Output> {
        try Own.poll(future.value.programPlace(Own.Value.self), context)
    }

    public static func poll(_ future: MutRef<Held>, _ context: Context, at location: Location) throws(Panic)
        -> Poll<Output>
    {
        try Own.poll(future.value.programPlace(Own.Value.self), context, at: location)
    }

    public static func pollInPlace(_ future: inout Held, _ context: Context, at location: Location) throws(Panic)
        -> Poll<Output>
    {
        let place = future.programPlace(Own.Value.self)
        var held = place.value
        defer { place.value = held }
        return try Own.pollInPlace(&held, context, at: location)
    }
}

/// The `ToOwned` of the program's value a function generic code holds was made of whose owned
/// form is its own type, as the impl of every `Clone` has it: the function of what it owns.
public struct ProgramToOwnedSelf<Own: ToOwnedWitness, Held: ProgramHolder>: ToOwnedWitness
    where Own.Owned == Own.Value
{
    public typealias Value = Held
    public typealias Owned = Held

    public static func toOwned(_ value: Held) throws(Panic) -> Held {
        value.remade(try Own.toOwned(value.programValue(Own.Value.self)))
    }

    public static func toOwned(_ value: Held, _ dropping: ((Held) throws(Panic) -> Void)?) throws(Panic) -> Held {
        value.remade(try Own.toOwned(value.programValue(Own.Value.self), programDroppingOwned(value, dropping)))
    }

    public static func borrow(_ owned: Held) throws(Panic) -> Held {
        owned
    }

    public static func cloneInto(
        _ value: Held, _ target: MutRef<Held>, _ dropping: ((Held) throws(Panic) -> Void)?
    ) throws(Panic) {
        let held = target.value
        try Own.cloneInto(
            value.programValue(Own.Value.self), held.programPlace(Own.Owned.self),
            programDroppingOwned(held, dropping))
    }
}

/// What drops a value `value`'s holder makes the function of with `dropping`, where it drops one.
func programDroppingOwned<Held: ProgramHolder, Owned>(
    _ value: Held, _ dropping: ((Held) throws(Panic) -> Void)?
) -> ((Owned) throws(Panic) -> Void)? {
    guard let dropping else { return nil }
    return { (owned: Owned) throws(Panic) in try dropping(value.remade(owned)) }
}

/// The `ToOwned` of the program's value a function generic code holds was made of whose owned
/// form is another type: what it owns as the impl has it, and the value it borrows of that the
/// function made of it.
public struct ProgramToOwned<Own: ToOwnedWitness, Making: ProgramMaking>: ToOwnedWitness
    where Making.Program == Own.Value
{
    public typealias Value = Making.Held
    public typealias Owned = Own.Owned

    public static func toOwned(_ value: Making.Held) throws(Panic) -> Owned {
        try Own.toOwned(value.programValue(Own.Value.self))
    }

    public static func toOwned(_ value: Making.Held, _ dropping: ((Owned) throws(Panic) -> Void)?) throws(Panic)
        -> Owned
    {
        try Own.toOwned(value.programValue(Own.Value.self), dropping)
    }

    public static func borrow(_ owned: Owned) throws(Panic) -> Making.Held {
        Making.made(try Own.borrow(owned))
    }

    public static func cloneInto(
        _ value: Making.Held, _ target: MutRef<Owned>, _ dropping: ((Owned) throws(Panic) -> Void)?
    ) throws(Panic) {
        try Own.cloneInto(value.programValue(Own.Value.self), target, dropping)
    }
}

/// The `FromResidual` of the program's value a function generic code holds was made of.
public struct ProgramFromResidual<Own: FromResidualWitness, Making: ProgramMaking>: FromResidualWitness
    where Making.Program == Own.Value
{
    public typealias Value = Making.Held
    public typealias Residual = Own.Residual

    public static func fromResidual(_ residual: Residual) throws(Panic) -> Making.Held {
        Making.made(try Own.fromResidual(residual))
    }

    public static func fromResidual(_ residual: Residual, at location: Location) throws(Panic) -> Making.Held {
        Making.made(try Own.fromResidual(residual, at: location))
    }
}

/// The `Try` of the program's value a function generic code holds was made of.
public struct ProgramTry<Own: TryWitness, Making: ProgramMaking>: TryWitness
    where Making.Program == Own.Value
{
    public typealias Value = Making.Held
    public typealias Output = Own.Output
    public typealias Residual = Own.Residual

    public static func fromOutput(_ output: Output) throws(Panic) -> Making.Held {
        Making.made(try Own.fromOutput(output))
    }

    public static func branch(_ value: Making.Held) throws(Panic) -> RustResult<Output, Residual> {
        try Own.branch(value.programValue(Own.Value.self))
    }

    public static func fromResidual(_ residual: Residual) throws(Panic) -> Making.Held {
        Making.made(try Own.fromResidual(residual))
    }

    public static func fromResidual(_ residual: Residual, at location: Location) throws(Panic) -> Making.Held {
        Making.made(try Own.fromResidual(residual, at: location))
    }
}

/// The `Try` of a type whose residual is a value of the program's that generic code holds as a
/// function: the type's own, its residual read through what holds it and made a function as the
/// type gives one.
public struct ProgramResidualTry<Own: TryWitness, Making: ProgramMaking>: TryWitness
    where Making.Program == Own.Residual
{
    public typealias Value = Own.Value
    public typealias Output = Own.Output
    public typealias Residual = Making.Held

    public static func fromOutput(_ output: Output) throws(Panic) -> Value {
        try Own.fromOutput(output)
    }

    public static func branch(_ value: Value) throws(Panic) -> RustResult<Output, Making.Held> {
        switch try Own.branch(value) {
        case .ok(let output): .ok(output)
        case .err(let residual): .err(Making.made(residual))
        }
    }

    public static func fromResidual(_ residual: Making.Held) throws(Panic) -> Value {
        try Own.fromResidual(residual.programValue(Own.Residual.self))
    }

    public static func fromResidual(_ residual: Making.Held, at location: Location) throws(Panic) -> Value {
        try Own.fromResidual(residual.programValue(Own.Residual.self), at: location)
    }
}

/// The `Residual` of the program's value a function generic code holds was made of: the type it
/// is the residual of, whose `Try` reads it through what holds it.
public struct ProgramResidual<Own: ResidualWitness, Making: ProgramMaking>: ResidualWitness
    where Making.Program == Own.Value
{
    public typealias Value = Making.Held
    public typealias Output = Own.Output
    public typealias TryType = Own.TryType
    public typealias TryTypeBound0 = ProgramResidualTry<Own.TryTypeBound0, Making>
}

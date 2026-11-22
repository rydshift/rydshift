// The traits of a value of the program's that a function generic code holds was made of that lend
// or take a value of its own type: what it lends is the function made of what it lends, and a
// place it lends the place of that function (`ProgramHolder.swift`, `OwningProgramForwarded.swift`).

/// `Deref` of an impl of the program's value a function generic code holds was made of whose
/// target is its own type: the function made of what it reaches.
public enum ProgramDerefSelf<Own: DerefWitness, Held: ProgramHolder>: DerefWitness
    where Own.Target == Own.Value
{
    public typealias Value = Held
    public typealias Target = Held

    public static func deref(_ value: Held) throws(Panic) -> Held {
        value.remade(try Own.deref(value.programValue(Own.Value.self)))
    }
}

/// `DerefMut` of an impl of the program's value a function generic code holds was made of whose
/// target is its own type: the place it reaches, as `AsMut<Self>`'s is.
public enum ProgramDerefMutSelf<Own: DerefMutWitness, Held: ProgramHolder>: DerefMutWitness
    where Own.Lent == MutRef<Own.Value>, Own.Bound0.Target == Own.Value
{
    public typealias Value = Held
    public typealias Lent = MutRef<Held>
    public typealias Bound0 = ProgramDerefSelf<Own.Bound0, Held>

    public static func derefMut(_ value: MutRef<Held>) throws(Panic) -> MutRef<Held> {
        programHeldPlace(value.value, try Own.derefMut(value.value.programPlace(Own.Value.self)))
    }
}

/// `Index` by a value of its own type, of an impl of the program's value a function generic code
/// holds was made of: the index read through what holds it.
public enum ProgramIndexBySelf<Own: IndexWitness, Held: ProgramHolder>: IndexWitness
    where Own.Idx == Own.Value
{
    public typealias Value = Held
    public typealias Idx = Held
    public typealias Output = Own.Output

    public static func index(_ value: Held, _ index: Held, at location: Location) throws(Panic) -> Own.Output {
        try Own.index(value.programValue(Own.Value.self), index.programValue(Own.Value.self), at: location)
    }
}

// What holds a value of the program's as a function generic code takes, which a witness of
// another trait of the value reads it through (`OwningProgram.swift`).

/// What holds a value of the program's as a function generic code takes: the runtime's `Owning`
/// made of it, which a witness of another trait of the value reads it through, whatever the
/// function takes and gives.
public protocol ProgramHolder: AnyObject {
    /// The place of the value it was made of.
    func programPlace<Program>(_ program: Program.Type) -> MutRef<Program>
    /// The value it was made of.
    func programValue<Program>(_ program: Program.Type) -> Program
    /// What holds `value`, another value of the type, made as this was.
    func remade<Program>(_ value: Program) -> Self
    /// `Clone::clone` at `location`, of the value it was made of.
    func cloned(at location: Location) throws(Panic) -> Self
    /// A copy of it, made as it was.
    func copied() -> Self
    /// Drops the value it holds, unless a call by `FnOnce` took it.
    func drop() throws(Panic)
}

extension Owning: ProgramHolder {}

/// The `Clone` of the program's value a function generic code holds was made of: the function
/// of a clone of the value, cloned at the location generic code clones at.
public struct ProgramClone<Cloned: CloneWitness, Held: ProgramHolder>: CloneWitness {
    public typealias Value = Held

    public static func clone(_ value: Held, at location: Location) throws(Panic) -> Held {
        try value.cloned(at: location)
    }
}

/// The `Copy` of the program's value a function generic code holds was made of: the function of
/// a copy of the value.
public struct ProgramCopy<Copied: CopyWitness, Held: ProgramHolder>: CopyWitness {
    public typealias Value = Held

    public static func copy(_ value: Held) -> Held {
        value.copied()
    }
}

/// How a witness of another trait of a value of the program's that a function generic code holds
/// was made of takes or gives a value of a type the trait names: the impl's own type, `Own`, as
/// generic code holds it, `Seen`, made of what holds the value where it is one of its type.
public protocol ProgramSide {
    associatedtype Holder: ProgramHolder
    associatedtype Own
    associatedtype Seen
    /// What the impl takes of what generic code hands.
    static func own(_ seen: Seen) -> Own
    /// What generic code holds of what the impl gives, of a value held by `holder`.
    static func seen(_ own: Own, from holder: Holder) -> Seen
}

/// A type the trait names that is not the program's type: as the impl has it.
public enum ProgramAsIs<Holder: ProgramHolder, Own>: ProgramSide {
    public typealias Seen = Own

    public static func own(_ seen: Own) -> Own { seen }

    public static func seen(_ own: Own, from holder: Holder) -> Own { own }
}

/// The program's type itself, which generic code holds as the function: read through its holder,
/// and given back made a function as the value's holder was.
public enum ProgramHeld<Holder: ProgramHolder, Own>: ProgramSide {
    public typealias Seen = Holder

    public static func own(_ seen: Holder) -> Own { seen.programValue(Own.self) }

    public static func seen(_ own: Own, from holder: Holder) -> Holder { holder.remade(own) }
}

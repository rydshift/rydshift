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
    associatedtype Holder
    associatedtype Own
    associatedtype Seen
    /// What the impl takes of what generic code hands.
    static func own(_ seen: Seen) -> Own
    /// What generic code holds of what the impl gives, of a value held by `holder`.
    static func seen(_ own: Own, from holder: Holder) -> Seen
}

/// A type the trait names that is not the program's type: as the impl has it.
public enum ProgramAsIs<Holder, Own>: ProgramSide {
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

/// The program's type itself, given back where no holder of the value is at hand, as what its
/// maker makes of it.
public enum ProgramMadeSide<Holder, Making: ProgramMaking>: ProgramSide {
    public typealias Own = Making.Program
    public typealias Seen = Making.Held

    public static func own(_ seen: Making.Held) -> Making.Program { seen.programValue(Making.Program.self) }

    public static func seen(_ own: Making.Program, from holder: Holder) -> Making.Held { Making.made(own) }
}

/// How a forwarder reaches the impl's own value of what generic code hands it.
public protocol ProgramAccess {
    associatedtype Value
    associatedtype Own
    static func place(_ value: MutRef<Value>) -> MutRef<Own>
    static func value(_ value: Value) -> Own
}

/// Through what holds a value of the program's, where generic code holds it as a function.
public enum ProgramThrough<Held: ProgramHolder, Own>: ProgramAccess {
    public typealias Value = Held

    public static func place(_ value: MutRef<Held>) -> MutRef<Own> { value.value.programPlace(Own.self) }

    public static func value(_ value: Held) -> Own { value.programValue(Own.self) }
}

/// As generic code holds it, where it holds the impl's own value: the iterator a value of the
/// program's makes.
public enum ProgramDirect<Own>: ProgramAccess {
    public typealias Value = Own

    public static func place(_ value: MutRef<Own>) -> MutRef<Own> { value }

    public static func value(_ value: Own) -> Own { value }
}

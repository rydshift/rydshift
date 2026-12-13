// A value of a type of the program's that implements a function trait, handed to generic code that
// takes it as a function: the `Owning` that calls the impl's method on the place that holds the
// value. Generic code gives it back as the value again, a `&mut` of it reaches the caller's own,
// and each other trait generic code is bound by is the value's, read through it.

/// What clones the program's value a function was made of, whatever its type.
protocol ProgramClones {
    var cloning: ((Location) throws(Panic) -> AnyObject)? { get }
}

/// The place of the program's value an `Owning` was made of, and whether a call by `FnOnce` took
/// the value out of it.
final class ProgramPlace<Program>: ProgramClones {
    var cloning: ((Location) throws(Panic) -> AnyObject)? { cloneAt }

    let place: MutRef<Program>
    var taken = false
    /// What makes the function of another value of the type, as this one was made.
    var remake: ((Program) -> AnyObject)?
    /// What makes the function of a clone of the value, cloned as generic code clones at a
    /// location.
    var cloneAt: ((Location) throws(Panic) -> AnyObject)?

    init(_ place: MutRef<Program>) {
        self.place = place
    }
}

extension Owning {
    /// The `Owning` of the program's value at `place`, which `call` calls the impl's method on; a
    /// call that `consumes` it, by `FnOnce`, takes the value. `glue` drops it, unless a call took
    /// it, and `clone`, the value's `Clone`, makes one of a clone of it at the location generic
    /// code clones it at, through its witness.
    public static func program<Program>(
        _ place: MutRef<Program>,
        consumes: Swift.Bool,
        _ call: @escaping (MutRef<Program>, repeat each Argument) throws(Panic) -> Output,
        drop glue: ((Program) throws(Panic) -> Void)?,
        clone: ((Program, Location) throws(Panic) -> Program)?
    ) -> Owning<repeat each Argument, Output> {
        let held = ProgramPlace(place)
        let made = Owning({ (argument: repeat each Argument) throws(Panic) -> Output in
            if consumes { held.taken = true }
            return try call(held.place, repeat each argument)
        }, drop: glue.map { (glue: @escaping (Program) throws(Panic) -> Void) in programDropping(held, glue) })
        made.program = held
        let remade = { (value: Program) -> Owning<repeat each Argument, Output> in
            Owning.program(MutRef(holding: value), consumes: consumes, call, drop: glue, clone: clone)
        }
        held.remake = programRemake(remade)
        if let clone {
            held.cloneAt = programCloneAt(held, clone, remade)
            made.remaking = Remaking(cloned: programUncloned(), copied: programCopied(held, remade))
        }
        return made
    }

    /// The `Owning` of the program's value `value`, moved into a place of its own.
    public static func program<Program>(
        holding value: Program,
        consumes: Swift.Bool,
        _ call: @escaping (MutRef<Program>, repeat each Argument) throws(Panic) -> Output,
        drop glue: ((Program) throws(Panic) -> Void)?,
        clone: ((Program, Location) throws(Panic) -> Program)?
    ) -> Owning<repeat each Argument, Output> {
        program(MutRef(holding: value), consumes: consumes, call, drop: glue, clone: clone)
    }

    /// The `Owning` of a value of the program's that generic code is lent: the caller's own place,
    /// which nothing drops through it.
    public static func lent<Program>(
        _ place: MutRef<Program>,
        _ call: @escaping (MutRef<Program>, repeat each Argument) throws(Panic) -> Output
    ) -> Owning<repeat each Argument, Output> {
        program(place, consumes: false, call, drop: nil, clone: nil)
    }

    /// This, made of the borrow of a function at `borrow`, which generic code that keeps this gives
    /// back as the borrow again.
    public func keeping<Borrow>(_ borrow: MutRef<Borrow>) -> Owning<repeat each Argument, Output> {
        program = ProgramPlace(borrow)
        return self
    }

    /// The place of the program's value it was made of, which generic code gives back as the
    /// value again.
    public func programPlace<Program>(_ program: Program.Type) -> MutRef<Program> {
        guard let held = self.program as? ProgramPlace<Program> else {
            fatalError("rydshift: a function value read as the program's value it was not made of")
        }
        return held.place
    }

    /// The program's value it was made of, which the caller holds again as it was given back.
    public func programValue<Program>(_ program: Program.Type) -> Program {
        programPlace(program).value
    }

    /// `Clone::clone` at `location`, where generic code clones it: of the program's value it was
    /// made of, where it was made of one, and otherwise made again as it was made.
    public func cloned(at location: Location) throws(Panic) -> Owning<repeat each Argument, Output> {
        guard let cloneAt = (program as? ProgramClones)?.cloning else { return try cloned() }
        guard let made = try cloneAt(location) as? Owning<repeat each Argument, Output> else {
            fatalError("rydshift: a clone of the program's value made another function than its own")
        }
        return made
    }

    /// The function of `value`, another value of the program's type, made as this one was.
    public func remade<Program>(_ value: Program) -> Owning<repeat each Argument, Output> {
        guard let held = program as? ProgramPlace<Program>,
              let made = held.remake?(value) as? Owning<repeat each Argument, Output>
        else {
            fatalError("rydshift: a function value remade of the program's value it was not made of")
        }
        return made
    }
}

// Each closure an `Owning` of the program's value holds is made apart from the type pack the
// `Owning` is generic at: Swift's compiler fails on one closure made inside another there.

/// What drops the value at `held` with `glue`, unless a call by `FnOnce` took it.
func programDropping<Program>(
    _ held: ProgramPlace<Program>, _ glue: @escaping (Program) throws(Panic) -> Void
) -> () throws(Panic) -> Void {
    { () throws(Panic) in
        guard !held.taken else { return }
        held.taken = true
        try glue(held.place.value)
    }
}

/// What makes the function of another value of the program's type, as an object.
func programRemake<Program, Made: AnyObject>(_ remade: @escaping (Program) -> Made) -> (Program) -> AnyObject {
    { (value: Program) -> AnyObject in remade(value) }
}

/// A clone asked of the program's value without a location: only the runtime's adapters of the
/// closures a standard function is handed clone so, which hold none of the program's values.
func programUncloned<Made>() -> () throws(Panic) -> Made {
    { () throws(Panic) -> Made in
        fatalError("rydshift: the program's value a function was made of, cloned with no location")
    }
}

/// What makes the function of a clone of the value at `held`, cloned at the location it is
/// handed, as an object.
func programCloneAt<Program, Made: AnyObject>(
    _ held: ProgramPlace<Program>, _ clone: @escaping (Program, Location) throws(Panic) -> Program,
    _ remade: @escaping (Program) -> Made
) -> (Location) throws(Panic) -> AnyObject {
    { (location: Location) throws(Panic) -> AnyObject in remade(try clone(held.place.value, location)) }
}

/// What makes the function of a copy of the value at `held`.
func programCopied<Program, Made>(
    _ held: ProgramPlace<Program>, _ remade: @escaping (Program) -> Made
) -> () -> Made {
    { () -> Made in remade(held.place.value) }
}

/// The `Debug` of the program's value a function generic code holds was made of.
public struct ProgramDebug<Shown: DebugWitness, Held: ProgramHolder>: DebugWitness {
    public typealias Value = Held

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Shown.fmt(value.programValue(Shown.Value.self), formatter)
    }
}

/// The `PartialEq` of the program's value a function generic code holds was made of, with what
/// generic code compares it with crossing as `OtherSide` says.
public struct ProgramPartialEq<Compared: PartialEqWitness, Held: ProgramHolder, OtherSide: ProgramSide>: PartialEqWitness
    where OtherSide.Own == Compared.Other, OtherSide.Holder == Held
{
    public typealias Value = Held
    public typealias Other = OtherSide.Seen

    public static var isEq: Swift.Bool { Compared.isEq }

    public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        try Compared.eq(value.programValue(Compared.Value.self), OtherSide.own(other), at: location)
    }

    public static func ne(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
        try Compared.ne(value.programValue(Compared.Value.self), OtherSide.own(other))
    }
}

/// The `PartialOrd` of the program's value a function generic code holds was made of, with what
/// generic code compares it with crossing as `OtherSide` says.
public struct ProgramPartialOrd<Compared: PartialOrdWitness, Held: ProgramHolder, OtherSide: ProgramSide>: PartialOrdWitness
    where OtherSide.Own == Compared.Other, OtherSide.Holder == Held
{
    public typealias Value = Held
    public typealias Other = OtherSide.Seen

    static func held(_ value: Value) -> Compared.Value { value.programValue(Compared.Value.self) }

    static func heldOther(_ other: Other) -> Compared.Other { OtherSide.own(other) }

    public static func partialCmp(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Ordering? {
        try Compared.partialCmp(held(value), heldOther(other), at: location)
    }

    public static func lt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        try Compared.lt(held(value), heldOther(other), at: location)
    }

    public static func le(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        try Compared.le(held(value), heldOther(other), at: location)
    }

    public static func gt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        try Compared.gt(held(value), heldOther(other), at: location)
    }

    public static func ge(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        try Compared.ge(held(value), heldOther(other), at: location)
    }

    public static func chainingLess(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
        try Compared.chainingLess(held(value), heldOther(other))
    }

    public static func chainingGreater(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
        try Compared.chainingGreater(held(value), heldOther(other))
    }
}

/// The `Ord` of the program's values two functions generic code holds were made of, whose impl
/// writes no `max`, `min` or `clamp` of its own: Rust's defaults, which choose one of the two
/// by `cmp`, and drop the other where generic code asks it to.
public struct ProgramOrd<Ordered: OrdWitness, Held: ProgramHolder>: OrdWitness {
    public typealias Value = Held
    public typealias Comparing = ProgramPartialOrd<Ordered.Comparing, Held, ProgramHeld<Held, Ordered.Value>>

    static func held(_ value: Value) -> Ordered.Value { value.programValue(Ordered.Value.self) }

    public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
        try Ordered.cmp(held(value), held(other))
    }

    public static func max(_ value: Value, _ other: Value) throws(Panic) -> Value {
        try cmp(value, other) == .Greater ? value : other
    }

    public static func min(_ value: Value, _ other: Value) throws(Panic) -> Value {
        try cmp(value, other) == .Greater ? other : value
    }

    public static func clamp(_ value: Value, _ low: Value, _ high: Value, at location: Location) throws(Panic) -> Value {
        if try cmp(value, low) == .Less { return low }
        if try cmp(value, high) == .Greater { return high }
        return value
    }

    public static func maxDropping<Glue: DropGlue>(
        _ value: Value, _ other: Value, _ dropValue: Glue.Type
    ) throws(Panic) -> Value where Glue.Value == Value {
        let chosen = try max(value, other)
        try Glue.drop(chosen === value ? other : value)
        return chosen
    }

    public static func minDropping<Glue: DropGlue>(
        _ value: Value, _ other: Value, _ dropValue: Glue.Type
    ) throws(Panic) -> Value where Glue.Value == Value {
        let chosen = try min(value, other)
        try Glue.drop(chosen === value ? other : value)
        return chosen
    }

    public static func clampDropping<Glue: DropGlue>(
        _ value: Value, _ low: Value, _ high: Value, _ dropValue: Glue.Type, at location: Location
    ) throws(Panic) -> Value where Glue.Value == Value {
        let chosen = try clamp(value, low, high, at: location)
        for candidate in [value, low, high] where candidate !== chosen { try Glue.drop(candidate) }
        return chosen
    }
}

/// The `Hash` of the program's value a function generic code holds was made of.
public struct ProgramHash<Hashed: HashWitness, Held: ProgramHolder>: HashWitness {
    public typealias Value = Held

    public static func hash<State, Hashing: HasherWitness>(
        _ value: Value, _ state: MutRef<State>, _ hashing: Hashing.Type
    ) throws(Panic) where Hashing.Value == State {
        try Hashed.hash(value.programValue(Hashed.Value.self), state, hashing)
    }

    public static func hashSlice<State, Hashing: HasherWitness>(
        _ values: ArraySlice<Value>, _ state: MutRef<State>, _ hashing: Hashing.Type
    ) throws(Panic) where Hashing.Value == State {
        try Hashed.hashSlice(
            ArraySlice(values.map { (value: Value) -> Hashed.Value in value.programValue(Hashed.Value.self) }),
            state, hashing)
    }
}

/// The `Ord` of the program's values two functions generic code holds were made of, whose impl
/// writes its own `max`, `min` or `clamp`: each the impl's, of the values, and what it gives the
/// function of that value. The impl's own drops what it does not give back.
public struct ProgramOrdOwn<Ordered: OrdWitness, Held: ProgramHolder>: OrdWitness {
    public typealias Value = Held
    public typealias Comparing = ProgramPartialOrd<Ordered.Comparing, Held, ProgramHeld<Held, Ordered.Value>>

    static func held(_ value: Value) -> Ordered.Value { value.programValue(Ordered.Value.self) }

    public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
        try Ordered.cmp(held(value), held(other))
    }

    public static func max(_ value: Value, _ other: Value) throws(Panic) -> Value {
        value.remade(try Ordered.max(held(value), held(other)))
    }

    public static func min(_ value: Value, _ other: Value) throws(Panic) -> Value {
        value.remade(try Ordered.min(held(value), held(other)))
    }

    public static func clamp(_ value: Value, _ low: Value, _ high: Value, at location: Location) throws(Panic) -> Value {
        value.remade(try Ordered.clamp(held(value), held(low), held(high), at: location))
    }

    public static func maxDropping<Glue: DropGlue>(
        _ value: Value, _ other: Value, _ dropValue: Glue.Type
    ) throws(Panic) -> Value where Glue.Value == Value {
        try max(value, other)
    }

    public static func minDropping<Glue: DropGlue>(
        _ value: Value, _ other: Value, _ dropValue: Glue.Type
    ) throws(Panic) -> Value where Glue.Value == Value {
        try min(value, other)
    }

    public static func clampDropping<Glue: DropGlue>(
        _ value: Value, _ low: Value, _ high: Value, _ dropValue: Glue.Type, at location: Location
    ) throws(Panic) -> Value where Glue.Value == Value {
        try clamp(value, low, high, at: location)
    }
}

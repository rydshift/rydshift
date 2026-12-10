// The traits of a value of the program's that make one, where a function generic code holds was
// made of the type: each the value's own impl, and what it makes the function made of the new
// value, as a maker the module declares for the type makes it (`ProgramHolder.swift`).

/// What makes the function of a new value of the program's type, as generic code that makes one
/// through a bound holds it.
public protocol ProgramMaking {
    associatedtype Program
    associatedtype Held: ProgramHolder
    static func made(_ value: Program) -> Held
}

/// The `Default` of the program's value a function generic code holds was made of.
public struct ProgramDefault<Own: DefaultWitness, Making: ProgramMaking>: DefaultWitness
    where Making.Program == Own.Value
{
    public typealias Value = Making.Held

    public static func `default`() throws(Panic) -> Making.Held {
        Making.made(try Own.default())
    }
}

/// The `From` of the program's value a function generic code holds was made of, what it converts
/// from crossing as `SourceSide` says.
public struct ProgramFrom<Own: FromWitness, Making: ProgramMaking, SourceSide: ProgramSide>: FromWitness
    where Making.Program == Own.Value, SourceSide.Own == Own.Source
{
    public typealias Value = Making.Held
    public typealias Source = SourceSide.Seen

    public static func from(_ value: Source) throws(Panic) -> Making.Held {
        Making.made(try Own.from(SourceSide.own(value)))
    }

    public static func from(_ value: Source, at location: Location) throws(Panic) -> Making.Held {
        Making.made(try Own.from(SourceSide.own(value), at: location))
    }
}

/// The `TryFrom` of the program's value a function generic code holds was made of, what it
/// converts from and the error crossing as `SourceSide` and `ErrorSide` say, no holder of the
/// value at hand.
public struct ProgramTryFrom<Own: TryFromWitness, Making: ProgramMaking, SourceSide: ProgramSide, ErrorSide: ProgramSide>: TryFromWitness
    where Making.Program == Own.Value, SourceSide.Own == Own.Source, ErrorSide.Own == Own.Error, ErrorSide.Holder == Void
{
    public typealias Value = Making.Held
    public typealias Source = SourceSide.Seen
    public typealias Error = ErrorSide.Seen

    static func held(_ made: RustResult<Own.Value, Own.Error>) -> RustResult<Making.Held, Error> {
        switch made {
        case .ok(let value): .ok(Making.made(value))
        case .err(let error): .err(ErrorSide.seen(error, from: ()))
        }
    }

    public static func tryFrom(_ value: Source) throws(Panic) -> RustResult<Making.Held, Error> {
        held(try Own.tryFrom(SourceSide.own(value)))
    }

    public static func tryFrom(_ value: Source, at location: Location) throws(Panic)
        -> RustResult<Making.Held, Error>
    {
        held(try Own.tryFrom(SourceSide.own(value), at: location))
    }

    public static func _dropError(_ error: Error) throws(Panic) {
        try Own._dropError(ErrorSide.own(error))
    }
}

/// The `FromStr` of the program's value a function generic code holds was made of.
public struct ProgramFromStr<Own: FromStrWitness, Making: ProgramMaking>: FromStrWitness
    where Making.Program == Own.Value
{
    public typealias Value = Making.Held
    public typealias Err = Own.Err

    public static func fromStr(_ text: Str) throws(Panic) -> RustResult<Making.Held, Err> {
        switch try Own.fromStr(text) {
        case .ok(let value): .ok(Making.made(value))
        case .err(let error): .err(error)
        }
    }

    public static func _dropErr(_ err: Err) throws(Panic) {
        try Own._dropErr(err)
    }
}

/// The `FromIterator` of the program's value a function generic code holds was made of.
public struct ProgramFromIterator<Own: FromIteratorWitness, Making: ProgramMaking>: FromIteratorWitness
    where Making.Program == Own.Value
{
    public typealias Value = Making.Held
    public typealias Item = Own.Item

    public static func fromIter<Iterable, Witness0: IntoIteratorWitness>(_ iterable: Iterable, _ witness0: Witness0.Type, at location: Location)
        throws(Panic) -> Making.Held where Witness0.Value == Iterable, Witness0.Item == Item
    {
        Making.made(try Own.fromIter(iterable, witness0, at: location))
    }
}

/// The `Sum` of the program's value a function generic code holds was made of.
public struct ProgramSum<Own: SumWitness, Making: ProgramMaking>: SumWitness
    where Making.Program == Own.Value
{
    public typealias Value = Making.Held
    public typealias Item = Own.Item

    public static func sum<Iterator, Witness0: IteratorWitness>(_ iterator: Iterator, _ witness0: Witness0.Type, at location: Location)
        throws(Panic) -> Making.Held where Witness0.Value == Iterator, Witness0.Item == Item
    {
        Making.made(try Own.sum(iterator, witness0, at: location))
    }
}

/// The `Product` of the program's value a function generic code holds was made of.
public struct ProgramProduct<Own: ProductWitness, Making: ProgramMaking>: ProductWitness
    where Making.Program == Own.Value
{
    public typealias Value = Making.Held
    public typealias Item = Own.Item

    public static func product<Iterator, Witness0: IteratorWitness>(_ iterator: Iterator, _ witness0: Witness0.Type, at location: Location)
        throws(Panic) -> Making.Held where Witness0.Value == Iterator, Witness0.Item == Item
    {
        Making.made(try Own.product(iterator, witness0, at: location))
    }
}

/// How generic code calls a function: by `Fn`, `FnMut` or `FnOnce`, which the maker of the
/// function of a new value makes it to be called by.
public enum ProgramCalledByFn {}
public enum ProgramCalledByFnMut {}
public enum ProgramCalledByFnOnce {}

/// The makers of the functions of new values of types of the program's that name a parameter of
/// the code that hands them to generic code, which no declaration of a module can name: each
/// registered by that code as it hands one, by the program's type, what holds it and how it is
/// called, which together decide how it is made.
public enum ProgramMakers {
    struct Key: Hashable {
        let program: ObjectIdentifier
        let held: ObjectIdentifier
        let called: ObjectIdentifier
    }

    static let lock = Monitor(.plain)
    nonisolated(unsafe) static var makers: [Key: Any] = [:]

    static func key<Program, Held, Called>(_ program: Program.Type, _ held: Held.Type, _ called: Called.Type) -> Key {
        Key(program: ObjectIdentifier(program), held: ObjectIdentifier(held), called: ObjectIdentifier(called))
    }

    /// Registers `make` as the maker of the function `Held` of a new `Program`, called as
    /// `Called` says.
    public static func register<Program, Held, Called>(
        _ program: Program.Type, _ held: Held.Type, _ called: Called.Type, _ make: @escaping (Program) -> Held
    ) {
        lock.locked { () -> Void in makers[key(program, held, called)] = make }
    }

    /// The maker registered of `Held` of a new `Program`, called as `Called` says.
    static func maker<Program, Held, Called>(
        _ program: Program.Type, _ held: Held.Type, _ called: Called.Type
    ) -> (Program) -> Held {
        let found = lock.locked { () -> Any? in makers[key(program, held, called)] }
        guard let make = found as? (Program) -> Held else {
            fatalError("rydshift: a new value of the program's made a function no code that handed one registered")
        }
        return make
    }
}

/// The maker of the function of a new value of a type of the program's that the code handing it
/// to generic code registered (`ProgramMakers`).
public enum ProgramRegistered<Program, Held: ProgramHolder, Called>: ProgramMaking {
    public static func made(_ value: Program) -> Held {
        ProgramMakers.maker(Program.self, Held.self, Called.self)(value)
    }
}

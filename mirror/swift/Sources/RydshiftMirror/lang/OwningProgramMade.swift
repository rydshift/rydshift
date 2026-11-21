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

/// The `From` of the program's value a function generic code holds was made of.
public struct ProgramFrom<Own: FromWitness, Making: ProgramMaking>: FromWitness
    where Making.Program == Own.Value
{
    public typealias Value = Making.Held
    public typealias Source = Own.Source

    public static func from(_ value: Source) throws(Panic) -> Making.Held {
        Making.made(try Own.from(value))
    }

    public static func from(_ value: Source, at location: Location) throws(Panic) -> Making.Held {
        Making.made(try Own.from(value, at: location))
    }
}

/// The `TryFrom` of the program's value a function generic code holds was made of.
public struct ProgramTryFrom<Own: TryFromWitness, Making: ProgramMaking>: TryFromWitness
    where Making.Program == Own.Value
{
    public typealias Value = Making.Held
    public typealias Source = Own.Source
    public typealias Error = Own.Error

    static func held(_ made: RustResult<Own.Value, Error>) -> RustResult<Making.Held, Error> {
        switch made {
        case .ok(let value): .ok(Making.made(value))
        case .err(let error): .err(error)
        }
    }

    public static func tryFrom(_ value: Source) throws(Panic) -> RustResult<Making.Held, Error> {
        held(try Own.tryFrom(value))
    }

    public static func tryFrom(_ value: Source, at location: Location) throws(Panic)
        -> RustResult<Making.Held, Error>
    {
        held(try Own.tryFrom(value, at: location))
    }

    public static func _dropError(_ error: Error) throws(Panic) {
        try Own._dropError(error)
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
    public typealias A = Own.A

    public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type)
        throws(Panic) -> Making.Held where Witness0.Value == I, Witness0.Item == A
    {
        Making.made(try Own.fromIter(iterable, witness0))
    }
}

/// The `Sum` of the program's value a function generic code holds was made of.
public struct ProgramSum<Own: SumWitness, Making: ProgramMaking>: SumWitness
    where Making.Program == Own.Value
{
    public typealias Value = Making.Held
    public typealias A = Own.A

    public static func sum<I, Witness0: IteratorWitness>(_ iterator: I, _ witness0: Witness0.Type)
        throws(Panic) -> Making.Held where Witness0.Value == I, Witness0.Item == A
    {
        Making.made(try Own.sum(iterator, witness0))
    }
}

/// The `Product` of the program's value a function generic code holds was made of.
public struct ProgramProduct<Own: ProductWitness, Making: ProgramMaking>: ProductWitness
    where Making.Program == Own.Value
{
    public typealias Value = Making.Held
    public typealias A = Own.A

    public static func product<I, Witness0: IteratorWitness>(_ iterator: I, _ witness0: Witness0.Type)
        throws(Panic) -> Making.Held where Witness0.Value == I, Witness0.Item == A
    {
        Making.made(try Own.product(iterator, witness0))
    }
}

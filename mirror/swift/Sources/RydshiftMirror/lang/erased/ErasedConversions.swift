// The conversion traits of a value of an associated type generic over parameters of its own, which
// generic code holds as another type than the impl's (`ErasedAssociated.swift`): each forwards to
// the impl's, what it converts from read as the impl's type and what it makes as the enum's.

/// `From<Source>` of such a value.
public protocol ErasedFrom: FromWitness {
    static var erased: any FromWitness.Type { get }
}

extension ErasedFrom {
    public static func from(_ value: Source) throws(Panic) -> Value {
        try erasedFrom(erased, value, Value.self, nil)
    }

    public static func from(_ value: Source, at location: Location) throws(Panic) -> Value {
        try erasedFrom(erased, value, Value.self, location)
    }
}

func erasedFrom<Witness: FromWitness, Source, Value>(
    _ witness: Witness.Type, _ value: Source, _ made: Value.Type, _ location: Location?
) throws(Panic) -> Value {
    let source = castOrAbort(value, Witness.Source.self, "Witness.Source")
    guard let location else { return castOrAbort(try Witness.from(source), Value.self, "Value") }
    return castOrAbort(try Witness.from(source, at: location), Value.self, "Value")
}

/// `Into<Target>` of such a value.
public protocol ErasedInto: IntoWitness {
    static var erased: any IntoWitness.Type { get }
}

extension ErasedInto {
    public static func into(_ value: Value) throws(Panic) -> Target {
        try erasedInto(erased, value, Target.self, nil)
    }

    public static func into(_ value: Value, at location: Location) throws(Panic) -> Target {
        try erasedInto(erased, value, Target.self, location)
    }
}

func erasedInto<Witness: IntoWitness, Value, Target>(
    _ witness: Witness.Type, _ value: Value, _ made: Target.Type, _ location: Location?
) throws(Panic) -> Target {
    let held = castOrAbort(value, Witness.Value.self, "Witness.Value")
    guard let location else { return castOrAbort(try Witness.into(held), Target.self, "Target") }
    return castOrAbort(try Witness.into(held, at: location), Target.self, "Target")
}

/// A result of the impl's types as one of the enum's.
func recastResult<Made, Failure, Value, Error>(
    _ result: RustResult<Made, Failure>, _ value: Value.Type, _ error: Error.Type
) -> RustResult<Value, Error> {
    switch result {
    case .ok(let made): return .ok(castOrAbort(made, Value.self, "Value"))
    case .err(let failure): return .err(castOrAbort(failure, Error.self, "Error"))
    }
}

/// `TryFrom<Source>` of such a value.
public protocol ErasedTryFrom: TryFromWitness {
    static var erased: any TryFromWitness.Type { get }
}

extension ErasedTryFrom {
    public static func tryFrom(_ value: Source) throws(Panic) -> RustResult<Value, Error> {
        try erasedTryFrom(erased, value, Value.self, Error.self, nil)
    }

    public static func tryFrom(
        _ value: Source, at location: Location
    ) throws(Panic) -> RustResult<Value, Error> {
        try erasedTryFrom(erased, value, Value.self, Error.self, location)
    }

    public static func _dropError(_ error: Error) throws(Panic) {
        try erasedTryFromDrop(erased, error)
    }
}

func erasedTryFrom<Witness: TryFromWitness, Source, Value, Failure>(
    _ witness: Witness.Type, _ value: Source, _ made: Value.Type, _ failure: Failure.Type,
    _ location: Location?
) throws(Panic) -> RustResult<Value, Failure> {
    let source = castOrAbort(value, Witness.Source.self, "Witness.Source")
    let result: RustResult<Witness.Value, Witness.Error>
    if let location {
        result = try Witness.tryFrom(source, at: location)
    } else {
        result = try Witness.tryFrom(source)
    }
    return recastResult(result, made, failure)
}

func erasedTryFromDrop<Witness: TryFromWitness, Failure>(
    _ witness: Witness.Type, _ error: Failure
) throws(Panic) {
    try Witness._dropError(castOrAbort(error, Witness.Error.self, "Witness.Error"))
}

/// `TryInto<Target>` of such a value.
public protocol ErasedTryInto: TryIntoWitness {
    static var erased: any TryIntoWitness.Type { get }
}

extension ErasedTryInto {
    public static func tryInto(_ value: Value) throws(Panic) -> RustResult<Target, Error> {
        try erasedTryInto(erased, value, Target.self, Error.self, nil)
    }

    public static func tryInto(
        _ value: Value, at location: Location
    ) throws(Panic) -> RustResult<Target, Error> {
        try erasedTryInto(erased, value, Target.self, Error.self, location)
    }

    public static func _dropError(_ error: Error) throws(Panic) {
        try erasedTryIntoDrop(erased, error)
    }
}

func erasedTryInto<Witness: TryIntoWitness, Value, Target, Failure>(
    _ witness: Witness.Type, _ value: Value, _ made: Target.Type, _ failure: Failure.Type,
    _ location: Location?
) throws(Panic) -> RustResult<Target, Failure> {
    let held = castOrAbort(value, Witness.Value.self, "Witness.Value")
    let result: RustResult<Witness.Target, Witness.Error>
    if let location {
        result = try Witness.tryInto(held, at: location)
    } else {
        result = try Witness.tryInto(held)
    }
    return recastResult(result, made, failure)
}

func erasedTryIntoDrop<Witness: TryIntoWitness, Failure>(
    _ witness: Witness.Type, _ error: Failure
) throws(Panic) {
    try Witness._dropError(castOrAbort(error, Witness.Error.self, "Witness.Error"))
}

/// `FromStr` of such a value.
public protocol ErasedFromStr: FromStrWitness {
    static var erased: any FromStrWitness.Type { get }
}

extension ErasedFromStr {
    public static func fromStr(_ text: Str) throws(Panic) -> RustResult<Value, Err> {
        try erasedFromStr(erased, text, Value.self, Err.self)
    }

    public static func _dropErr(_ err: Err) throws(Panic) {
        try erasedFromStrDrop(erased, err)
    }
}

func erasedFromStr<Witness: FromStrWitness, Value, Failure>(
    _ witness: Witness.Type, _ text: Str, _ made: Value.Type, _ failure: Failure.Type
) throws(Panic) -> RustResult<Value, Failure> {
    let result = try Witness.fromStr(text)
    return recastResult(result, made, failure)
}

func erasedFromStrDrop<Witness: FromStrWitness, Failure>(
    _ witness: Witness.Type, _ err: Failure
) throws(Panic) {
    try Witness._dropErr(castOrAbort(err, Witness.Err.self, "Witness.Err"))
}

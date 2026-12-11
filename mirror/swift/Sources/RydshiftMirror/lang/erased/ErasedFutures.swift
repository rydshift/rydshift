// `Future` of a value of an associated type generic over parameters of its own, which generic code
// holds as another type than the impl's (`ErasedAssociated.swift`): each poll forwards to the
// impl's, handed the place as one of the impl's type, what it gives read as the enum's `Output`.

/// `Future` of such a value.
public protocol ErasedFuture: FutureWitness {
    static var erased: any FutureWitness.Type { get }
}

extension ErasedFuture {
    public static func poll(_ future: MutRef<Value>, _ context: Context) throws(Panic) -> Poll<Output> {
        try erasedPoll(erased, future, context, Output.self, nil)
    }

    public static func poll(_ future: MutRef<Value>, _ context: Context, at location: Location) throws(Panic)
        -> Poll<Output>
    {
        try erasedPoll(erased, future, context, Output.self, location)
    }
}

func erasedPoll<Witness: FutureWitness, Value, Output>(
    _ witness: Witness.Type, _ future: MutRef<Value>, _ context: Context, _ output: Output.Type,
    _ location: Location?
) throws(Panic) -> Poll<Output> {
    let place = future.recast(Witness.Value.self)
    let polled: Poll<Witness.Output>
    if let location {
        polled = try Witness.poll(place, context, at: location)
    } else {
        polled = try Witness.poll(place, context)
    }
    switch polled {
    case .ready(let value): return .ready(castOrAbort(value, Output.self, "Output"))
    case .pending: return .pending
    }
}

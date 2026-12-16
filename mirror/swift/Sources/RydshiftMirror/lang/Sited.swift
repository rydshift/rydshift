// A closure the standard library calls from more than one of its lines, which a closure that
// tracks its caller is handed the line of each call of, and the line of the `FnMut` method it
// calls it through.

/// `plain`, or, where the closure tracks its caller, `located` handed `site`.
func sited<Result>(
    _ plain: @escaping () throws(Panic) -> Result,
    _ located: ((Location, Location) throws(Panic) -> Result)?,
    at site: Location
) -> () throws(Panic) -> Result {
    guard let located else { return plain }
    return { () throws(Panic) in try located(site, StdLocations.current.library.fnMutCallMut) }
}

func sited<Argument, Result>(
    _ plain: @escaping (Argument) throws(Panic) -> Result,
    _ located: ((Argument, Location, Location) throws(Panic) -> Result)?,
    at site: Location
) -> (Argument) throws(Panic) -> Result {
    guard let located else { return plain }
    return { (argument: Argument) throws(Panic) in
        try located(argument, site, StdLocations.current.library.fnMutCallMut)
    }
}

func sited<First, Second, Result>(
    _ plain: @escaping (First, Second) throws(Panic) -> Result,
    _ located: ((First, Second, Location, Location) throws(Panic) -> Result)?,
    at site: Location
) -> (First, Second) throws(Panic) -> Result {
    guard let located else { return plain }
    return { (first: First, second: Second) throws(Panic) in
        try located(first, second, site, StdLocations.current.library.fnMutCallMut)
    }
}

/// A located closure called where no site of the library's says otherwise: as `map` calls it.
func unsited<Result>(
    _ located: @escaping (Location, Location) throws(Panic) -> Result
) -> () throws(Panic) -> Result {
    { () throws(Panic) in
        try located(StdLocations.current.iterators.mapClosureCall, StdLocations.current.library.fnMutCallMut)
    }
}

func unsited<Argument, Result>(
    _ located: @escaping (Argument, Location, Location) throws(Panic) -> Result
) -> (Argument) throws(Panic) -> Result {
    { (argument: Argument) throws(Panic) in
        try located(argument, StdLocations.current.iterators.mapClosureCall, StdLocations.current.library.fnMutCallMut)
    }
}

func unsited<First, Second, Result>(
    _ located: @escaping (First, Second, Location, Location) throws(Panic) -> Result
) -> (First, Second) throws(Panic) -> Result {
    { (first: First, second: Second) throws(Panic) in
        try located(
            first, second, StdLocations.current.iterators.mapClosureCall, StdLocations.current.library.fnMutCallMut)
    }
}

/// `located`, a folder that tracks its caller, handed `site` at each call.
func handing<First, Second, Result>(
    _ located: @escaping (First, Second, Location, Location) throws(Panic) -> Result, at site: Location
) -> (First, Second) throws(Panic) -> Result {
    { (first: First, second: Second) throws(Panic) in
        try located(first, second, site, StdLocations.current.library.fnMutCallMut)
    }
}

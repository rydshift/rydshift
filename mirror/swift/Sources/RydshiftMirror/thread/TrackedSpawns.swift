// The spawns of a closure that tracks its caller: a thread calls it from one line of
// `__rust_begin_short_backtrace`, through `FnOnce::call_once`.

/// `body`, called as Rust's thread calls it.
func spawnedFrom<Element>(
    _ body: @escaping (Location, Location) throws(Panic) -> Element
) -> () throws(Panic) -> Element {
    { () throws(Panic) -> Element in
        try body(StdLocations.current.iterators.threadSpawnCalled, StdLocations.current.library.fnOnceCallOnce)
    }
}

extension Threads {
    @discardableResult
    public static func spawn<Element>(
        _ body: @escaping (Location, Location) throws(Panic) -> Element, drop: ((Element) throws(Panic) -> Void)?
    ) throws(Panic) -> JoinHandle<Element> {
        try spawn(spawnedFrom(body), drop: drop)
    }
}

extension ThreadScope {
    @discardableResult
    public func spawn<Element>(
        _ body: @escaping (Location, Location) throws(Panic) -> Element, drop: ((Element) throws(Panic) -> Void)?
    ) throws(Panic) -> ScopedJoinHandle<Element> {
        try spawn(spawnedFrom(body), drop: drop)
    }
}

extension ThreadBuilder {
    @discardableResult
    public func spawn<Element>(
        _ body: @escaping (Location, Location) throws(Panic) -> Element, drop: ((Element) throws(Panic) -> Void)?
    ) throws(Panic) -> RustResult<JoinHandle<Element>, IoError> {
        try spawn(spawnedFrom(body), drop: drop)
    }

    @discardableResult
    public func spawnScoped<Element>(
        _ scope: ThreadScope, _ body: @escaping (Location, Location) throws(Panic) -> Element,
        drop: ((Element) throws(Panic) -> Void)?
    ) throws(Panic) -> RustResult<ScopedJoinHandle<Element>, IoError> {
        try spawnScoped(scope, spawnedFrom(body), drop: drop)
    }
}

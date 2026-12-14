// An async closure that owns what it captured by move: an `Owning` whose future may borrow it. A
// call that consumes the closure drops it while the future it gave is not yet polled, and what it
// owns is that future's from then on. Every other drop of it comes after its futures'.

/// The future the last call of an async closure gave, while something still holds it.
private final class LastFuture<Value> {
    weak var future: Future<Value>?
}

extension LastFuture {
    /// What drops `glue`'s values, through the last future where it is not yet polled.
    func handing(_ glue: @escaping () throws(Panic) -> Void) -> () throws(Panic) -> Void {
        { () throws(Panic) in
            guard let future = self.future, future.holdUnpolled(glue) else {
                try glue()
                return
            }
        }
    }

    /// `call`, which notes the future it gives.
    func noting<each Argument>(
        _ call: @escaping (repeat each Argument) throws(Panic) -> Future<Value>
    ) -> (repeat each Argument) throws(Panic) -> Future<Value> {
        { (argument: repeat each Argument) throws(Panic) -> Future<Value> in
            let future = try call(repeat each argument)
            self.future = future
            return future
        }
    }
}

extension Owning {
    /// An async closure that owns what `glue` drops.
    public convenience init<Value>(
        _ call: @escaping (repeat each Argument) throws(Panic) -> Future<Value>,
        futureDrops glue: @escaping () throws(Panic) -> Void
    ) where Output == Future<Value> {
        let last = LastFuture<Value>()
        self.init(last.noting(call), drop: last.handing(glue))
    }

    /// The same, made again from clones of what it holds by `cloned`, and from copies of it by
    /// `copied`.
    public convenience init<Value>(
        _ call: @escaping (repeat each Argument) throws(Panic) -> Future<Value>,
        futureDrops glue: (() throws(Panic) -> Void)?,
        cloned: @escaping () throws(Panic) -> Owning<repeat each Argument, Output>,
        copied: @escaping () -> Owning<repeat each Argument, Output>
    ) where Output == Future<Value> {
        guard let glue else {
            self.init(call, drop: nil, cloned: cloned, copied: copied)
            return
        }
        let last = LastFuture<Value>()
        self.init(last.noting(call), drop: last.handing(glue), cloned: cloned, copied: copied)
    }
}

// A future handed to or given back by generic code that holds what it gives otherwise than the
// caller does, as a closure the callee takes as a function.

extension Future {
    /// This future as the other side of a generic call holds it: a view that polls this one where
    /// it is polled, handing on the location, gives what it gives crossed by `toward`, and drops
    /// it where it is dropped. What a poll after it ended panics with is this one's.
    public func crossed<Other>(_ toward: @escaping (Output) -> Other) -> Future<Other> {
        let original = self
        return Future<Other>(
            { (resumed: Resumption) throws(Panic) -> Poll<Other> in
                switch resumed {
                case .polled(let context, .some(let location)):
                    return try original.poll(context, at: location).map(toward)
                case .polled(let context, .none):
                    return try original.poll(context).map(toward)
                case .dropped:
                    try original.drop()
                    return .pending
                }
            },
            dropUnstarted: { () throws(Panic) in try original.drop() },
            afterCompletion: nil,
            afterPanic: nil)
    }
}

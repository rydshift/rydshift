// A thread's key handed across a call whose sides hold its value otherwise: a view of the key,
// whose every thread's slot is the original's. A read makes the thread's value the other side's,
// first making it by the original's initializer as the original would, and a value the view stores
// or drops is made back and stored or dropped as the original's.

/// What a view of a key reads and writes of the key it views, as its own value.
struct LocalViewing<Value> {
    let accessed: () throws(Panic) -> Value?
    let slot: () -> LocalSlot<Value>?
    let store: (Value) -> Void
}

extension LocalKey {
    /// The key as the other side holds it: each thread's value made `toward` as it is read, in a
    /// place both sides reach, and each value it stores made `back` into the original's slot.
    public func placed<Other>(
        _ toward: @escaping (Value) -> Other, _ back: @escaping (Other) -> Value
    ) -> LocalKey<Other> {
        let initial = { () throws(Panic) -> Other in toward(try self.initializer()) }
        let view: LocalKey<Other>
        if let drop {
            let dropping = { (value: Other) throws(Panic) in try drop(back(value)) }
            view = made == .constantly
                ? LocalKey<Other>(constant: initial, drop: dropping)
                : LocalKey<Other>(initial, drop: dropping)
        } else {
            view = LocalKey<Other>(initial)
        }
        view.viewing = LocalViewing<Other>(
            accessed: { () throws(Panic) -> Other? in try self.accessed().map(toward) },
            slot: { () -> LocalSlot<Other>? in
                guard let held = self.slot else { return nil }
                switch held.state {
                case .alive(let value): return LocalSlot<Other>(toward(value))
                case .destroyed: return LocalSlot<Other>(state: .destroyed)
                }
            },
            store: { (value: Other) in self.store(back(value)) })
        return view
    }
}

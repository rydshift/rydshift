// `Clone` of the standard library's sources of items and of a flattening adapter, as
// `Clones.swift` makes the adapters'.

extension Repeat {
    /// `Repeat<A>` derives `Clone`: a clone of its value.
    public enum Clone<ValueClone: CloneWitness>: CloneWitness where ValueClone.Value == Item {
        public typealias Value = Repeat<Item>

        public static func clone(_ value: Repeat<Item>, at location: Location) throws(Panic) -> Repeat<Item> {
            Repeat(
                try ValueClone.clone(value.value, at: StdLocations.current.iterators.repeatClone),
                value.clone
            ).dropsAs(value)
        }
    }
}

extension FromFn {
    /// `FromFn<F>` derives `Clone`.
    public enum Clone: CloneWitness {
        public typealias Value = FromFn<Item>

        public static func clone(_ value: FromFn<Item>, at location: Location) throws(Panic) -> FromFn<Item> {
            if let remaking = value.remaking {
                return FromFn(try remaking.cloned()).dropsAs(value)
            }
            return FromFn(value.producer).dropsAs(value)
        }
    }
}

extension Successors {
    /// `Successors<T, F>` derives `Clone`: a clone of what it gives next, where it has one.
    public enum Clone<ValueClone: CloneWitness>: CloneWitness where ValueClone.Value == Item {
        public typealias Value = Successors<Item>

        public static func clone(_ value: Successors<Item>, at location: Location) throws(Panic) -> Successors<Item> {
            var pending: Item? = nil
            if let held = value.pending {
                pending = try ValueClone.clone(
                    held, at: StdLocations.current.library.optionCloneValue)
            }
            if let remaking = value.remaking {
                do {
                    let cloned = try remaking.cloned()
                    return Successors(pending, cloned).dropsAs(value)
                } catch let panic {
                    if let pending {
                        Panics.unwinding(panic) { () throws(Panic) in try value.discard(pending) }
                    }
                    throw panic
                }
            }
            return Successors(pending, value.successor).dropsAs(value)
        }
    }
}

extension FlattenIter {
    /// `Flatten<I>` and `FlatMap<I, U, F>` clone their `FlattenCompat`, which derives `Clone`: the
    /// fused source, then the inner iterator at the front, then the one at the back.
    public enum Clone<SourceClone: CloneWitness, InnerClone: CloneWitness>: CloneWitness
    where SourceClone.Value == Iter<Source>, InnerClone.Value == Iter<Item> {
        public typealias Value = FlattenIter<Source, Item>

        public static func clone(_ value: FlattenIter<Source, Item>, at location: Location) throws(Panic) -> FlattenIter<Source, Item> {
            let source = try FuseIter<Source>.Clone<SourceClone>.clone(
                value.source, at: StdLocations.current.library.optionCloneValue)
            let front = try source.whileHeld { () throws(Panic) -> Iter<Item>? in
                guard let held = value.front else { return nil }
                return try InnerClone.clone(
                    held, at: StdLocations.current.library.optionCloneValue)
            }
            let back: Iter<Item>?
            do {
                if let held = value.back {
                    back = try InnerClone.clone(
                        held, at: StdLocations.current.library.optionCloneValue)
                } else {
                    back = nil
                }
            } catch let panic {
                Panics.unwinding(panic) { () throws(Panic) in
                    try Panics.withCleanup({ () throws(Panic) in try front?.drop() }) { () throws(Panic) in
                        try source.drop()
                    }
                }
                throw panic
            }
            return FlattenIter(source, front, back, as: value).dropsAs(value)
        }
    }
}

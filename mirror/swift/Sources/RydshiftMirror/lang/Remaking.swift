// A closure whose clone copies what it holds: an `Owning` that can be made again, from clones of
// what it holds, as Rust's `Clone` of a closure clones each value it took in the order it took
// them, or from copies of them, as Rust copies a closure that is `Copy`. A Swift closure shares
// what it captured, so a copy of one would share it.

/// How an `Owning` is made again: by the function that made it, of clones or of copies of what
/// it holds then.
struct Remaking<each Argument, Output> {
    let cloned: () throws(Panic) -> Owning<repeat each Argument, Output>
    let copied: () -> Owning<repeat each Argument, Output>
}

extension Owning {
    /// A closure that owns what it holds, which `drop` drops, made again from clones of it by
    /// `cloned`, and from copies of it by `copied`.
    public convenience init(
        _ call: @escaping (repeat each Argument) throws(Panic) -> Output,
        drop glue: (() throws(Panic) -> Void)?,
        cloned: @escaping () throws(Panic) -> Owning<repeat each Argument, Output>,
        copied: @escaping () -> Owning<repeat each Argument, Output>
    ) {
        self.init(call, drop: glue)
        remaking = Remaking(cloned: cloned, copied: copied)
    }

    /// `Clone::clone`: made again from clones of what it holds, or itself where it holds nothing
    /// a clone copies.
    public func cloned() throws(Panic) -> Owning<repeat each Argument, Output> {
        guard let remaking else { return self }
        return try remaking.cloned()
    }

    /// A copy, of a closure that is `Copy`: made again from copies of what it holds, or itself
    /// where it holds nothing a clone copies.
    public func copied() -> Owning<repeat each Argument, Output> {
        guard let remaking else { return self }
        return remaking.copied()
    }
}

extension Owning {
    /// This closure as the function `adapt` makes of it, which takes and gives what that does: a
    /// drop drops this, and a clone or a copy is made of this one's clone or copy the same way.
    public func adapted<each Taken, Given>(
        _ adapt: @escaping (Owning<repeat each Argument, Output>) -> (repeat each Taken) throws(Panic) -> Given
    ) -> Owning<repeat each Taken, Given> {
        let made = Owning<repeat each Taken, Given>(adapt(self), drop: { () throws(Panic) in try self.drop() })
        made.program = program
        if let remaking {
            made.remaking = Remaking(
                cloned: { () throws(Panic) in try remaking.cloned().adapted(adapt) },
                copied: { remaking.copied().adapted(adapt) }
            )
        }
        return made
    }

    /// Takes the function `adapt` makes of `other`, and what `other` owns, in place: a write
    /// through a `&mut` of this one, which generic code takes as `other`'s type, and which has
    /// dropped what this one owned already.
    public func assign<each Taken, Given>(
        _ other: Owning<repeat each Taken, Given>,
        _ adapt: @escaping (Owning<repeat each Taken, Given>) -> (repeat each Argument) throws(Panic) -> Output
    ) {
        function = adapt(other)
        glue = { () throws(Panic) in try other.drop() }
        program = other.program
        remaking = other.remaking.map { remade in
            Remaking(
                cloned: { () throws(Panic) in try remade.cloned().adapted(adapt) },
                copied: { remade.copied().adapted(adapt) }
            )
        }
    }
}

/// The compiler's own `Copy` of a closure that is an `Owning`: it is made again of copies of what it
/// holds.
public struct OwningCopy<each Argument, Output>: CopyWitness {
    public typealias Value = Owning<repeat each Argument, Output>

    public static func copy(_ value: Owning<repeat each Argument, Output>) -> Owning<repeat each Argument, Output> {
        value.copied()
    }
}

/// The compiler's own `Clone` of a closure that is an `Owning`: it is made again.
public struct OwningClone<each Argument, Output>: CloneWitness {
    public typealias Value = Owning<repeat each Argument, Output>

    public static func clone(
        _ value: Owning<repeat each Argument, Output>
    , at location: Location) throws(Panic) -> Owning<repeat each Argument, Output> {
        try value.cloned(at: location)
    }
}

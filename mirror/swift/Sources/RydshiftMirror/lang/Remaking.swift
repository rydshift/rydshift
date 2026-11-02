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

/// The compiler's own `Clone` of a closure that is an `Owning`: it is made again.
public struct OwningClone<each Argument, Output>: CloneWitness {
    public typealias Value = Owning<repeat each Argument, Output>

    public static func clone(
        _ value: Owning<repeat each Argument, Output>
    , at location: Location) throws(Panic) -> Owning<repeat each Argument, Output> {
        try value.cloned()
    }
}

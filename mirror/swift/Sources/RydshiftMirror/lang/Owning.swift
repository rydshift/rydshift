/// A function value that owns what it captured by move: a closure holding a value with drop glue,
/// or a `dyn Fn…`, which owns what the closure behind it owns. A move shares the object, and
/// what Rust says drops it drops it once, through `drop`. It is generic at what the function takes
/// and gives rather than at the function's type: Swift does not compile a closure that throws
/// `Panic` held as a value of a generic type.
public final class Owning<each Argument, Output> {
    /// The function it calls, which a `&mut` of a function's place is written with.
    public let function: (repeat each Argument) throws(Panic) -> Output
    var glue: (() throws(Panic) -> Void)?
    /// How it is made again, where its clone copies what it holds (`Remaking.swift`).
    var remaking: Remaking<repeat each Argument, Output>?

    public init(
        _ call: @escaping (repeat each Argument) throws(Panic) -> Output,
        drop glue: (() throws(Panic) -> Void)?
    ) {
        self.function = call
        self.glue = glue
    }

    /// Calls the function.
    public func call(_ argument: repeat each Argument) throws(Panic) -> Output {
        try function(repeat each argument)
    }

    /// Drops what it owns, the first time.
    public func drop() throws(Panic) {
        guard let glue else { return }
        self.glue = nil
        try glue()
    }
}

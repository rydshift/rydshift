/// A function value that owns what it captured by move: a closure holding a value with drop glue,
/// or a `dyn Fn…`, which owns what the closure behind it owns. A move shares the object, and
/// what Rust says drops it drops it once, through `drop`. It is generic at what the function takes
/// and gives rather than at the function's type: Swift does not compile a closure that throws
/// `Panic` held as a value of a generic type.
public final class Owning<each Argument, Output> {
    /// The function it calls, which a `&mut` of a function's place is written with.
    public var function: (repeat each Argument) throws(Panic) -> Output
    var glue: (() throws(Panic) -> Void)?
    /// How it is made again, where its clone copies what it holds (`Remaking.swift`).
    var remaking: Remaking<repeat each Argument, Output>?
    /// The place of the program's value it was made of, where it is one of a type of the
    /// program's that implements a function trait (`OwningProgram.swift`).
    var program: AnyObject?
    /// The address of the function pointer it was made of, where a box of one is.
    public var address: Swift.UInt = 0
    /// Where it lies where it holds a zero-sized function: at its alignment, as Rust's box of one
    /// does.
    public var dangling: Swift.UInt? = nil
    /// The address of the vtable it was made a trait object with, one for each type it is made of
    /// and each function trait, as rustc's.
    public var vtable: Swift.UInt = 0

    public init(
        _ call: @escaping (repeat each Argument) throws(Panic) -> Output,
        drop glue: (() throws(Panic) -> Void)?
    ) {
        self.function = call
        self.glue = glue
    }

    /// A box of a function pointer: its function, `call`, at its address.
    public init(_ call: @escaping (repeat each Argument) throws(Panic) -> Output, address: Swift.UInt) {
        self.function = call
        self.glue = nil
        self.address = address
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

    /// `mem::replace` through a `&mut` of it, which is the object: it takes what `other` holds in
    /// place, and its old contents leave as `other`.
    public func replace(
        with other: Owning<repeat each Argument, Output>
    ) -> Owning<repeat each Argument, Output> {
        swap(with: other)
        return other
    }

    /// `mem::swap` of two `&mut`s of function values, each the object.
    public func swap(with other: Owning<repeat each Argument, Output>) {
        if self === other { return }
        // Swift's generic `swap` cannot abstract a function over a type pack.
        let held = function
        function = other.function
        other.function = held
        Swift.swap(&glue, &other.glue)
        Swift.swap(&remaking, &other.remaking)
        Swift.swap(&program, &other.program)
        Swift.swap(&address, &other.address)
    }
}

/// The drop glue generic code uses where a callable is the runtime's `Owning` itself. A struct,
/// as Swift gives no enum a type pack.
public struct OwningGlue<each Argument, Output>: DropGlue {
    public typealias Value = Owning<repeat each Argument, Output>

    public static func drop(_ value: Value) throws(Panic) {
        try value.drop()
    }
}

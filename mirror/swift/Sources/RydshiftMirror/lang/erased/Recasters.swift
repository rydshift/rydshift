// What makes a value one side of a call holds one of the type the other side holds, and back,
// as a type: what a witness handed as a metatype converts by, where Swift's cast does not make
// the one the other, as `Vec<Any>` and `Vec<V>`. A recaster is a leaf, the same type, a cast, or
// one of a type that holds values made around the recaster of what it holds
// (`RecastingWitnesses.swift`, `docs/swift-runtime.md`).

/// What makes a value of `Held` one of `Target`, and back.
public protocol Recaster {
    associatedtype Held
    associatedtype Target
    static func made(_ held: Held) -> Target
    static func back(_ target: Target) -> Held
}

/// A value of a type both sides hold alike, made as itself.
public enum SameRecaster<Value>: Recaster {
    public typealias Held = Value
    public typealias Target = Value

    @inlinable
    public static func made(_ held: Value) -> Value { held }

    @inlinable
    public static func back(_ target: Value) -> Value { target }
}

/// Two types Swift's cast makes each of the other: `Any` and what it holds, or tuples, optionals
/// and arrays of such parts.
public enum CastRecaster<Held, Target>: Recaster {
    @inlinable
    public static func made(_ held: Held) -> Target { held as! Target }

    @inlinable
    public static func back(_ target: Target) -> Held { target as! Held }
}

/// `Inverted` the other way.
public enum InverseRecaster<Inverted: Recaster>: Recaster {
    public typealias Held = Inverted.Target
    public typealias Target = Inverted.Held

    @inlinable
    public static func made(_ held: Inverted.Target) -> Inverted.Held { Inverted.back(held) }

    @inlinable
    public static func back(_ target: Inverted.Held) -> Inverted.Target { Inverted.made(target) }
}

/// `First`, then `Second` of what it makes.
public enum ComposedRecaster<First: Recaster, Second: Recaster>: Recaster
where First.Target == Second.Held {
    public typealias Held = First.Held
    public typealias Target = Second.Target

    @inlinable
    public static func made(_ held: First.Held) -> Second.Target { Second.made(First.made(held)) }

    @inlinable
    public static func back(_ target: Second.Target) -> First.Held { First.back(Second.back(target)) }
}

/// A Swift optional, what it holds made by `Part`.
public enum OptionalRecaster<Part: Recaster>: Recaster {
    public typealias Held = Part.Held?
    public typealias Target = Part.Target?

    public static func made(_ held: Part.Held?) -> Part.Target? { held.map(Part.made) }

    public static func back(_ target: Part.Target?) -> Part.Held? { target.map(Part.back) }
}

/// A Swift array, each element made by `Part`.
public enum ArrayRecaster<Part: Recaster>: Recaster {
    public typealias Held = [Part.Held]
    public typealias Target = [Part.Target]

    public static func made(_ held: [Part.Held]) -> [Part.Target] { held.map(Part.made) }

    public static func back(_ target: [Part.Target]) -> [Part.Held] { target.map(Part.back) }
}

/// A vector, made again of each element made by `Part`.
public enum VecRecaster<Part: Recaster>: Recaster {
    public typealias Held = Vec<Part.Held>
    public typealias Target = Vec<Part.Target>

    public static func made(_ held: Vec<Part.Held>) -> Vec<Part.Target> { held.crossed(Part.made) }

    public static func back(_ target: Vec<Part.Target>) -> Vec<Part.Held> { target.crossed(Part.back) }
}

/// A deque, made again of each element made by `Part`.
public enum VecDequeRecaster<Part: Recaster>: Recaster {
    public typealias Held = VecDeque<Part.Held>
    public typealias Target = VecDeque<Part.Target>

    public static func made(_ held: VecDeque<Part.Held>) -> VecDeque<Part.Target> {
        held.crossed(Part.made)
    }

    public static func back(_ target: VecDeque<Part.Target>) -> VecDeque<Part.Held> {
        target.crossed(Part.back)
    }
}

/// A box, made again around what it holds made by `Part`.
public enum BoxRecaster<Part: Recaster>: Recaster {
    public typealias Held = Box<Part.Held>
    public typealias Target = Box<Part.Target>

    public static func made(_ held: Box<Part.Held>) -> Box<Part.Target> { Box(Part.made(held.value)) }

    public static func back(_ target: Box<Part.Target>) -> Box<Part.Held> { Box(Part.back(target.value)) }
}

/// A result, what it holds either way made by `Ok` or `Err`.
public enum ResultRecaster<Ok: Recaster, Err: Recaster>: Recaster {
    public typealias Held = RustResult<Ok.Held, Err.Held>
    public typealias Target = RustResult<Ok.Target, Err.Target>

    public static func made(_ held: Held) -> Target { held.map(Ok.made).mapErr(Err.made) }

    public static func back(_ target: Target) -> Held { target.map(Ok.back).mapErr(Err.back) }
}

/// A `&mut`, the same place read made by `Part` and written made back.
public enum MutRefRecaster<Part: Recaster>: Recaster {
    public typealias Held = MutRef<Part.Held>
    public typealias Target = MutRef<Part.Target>

    public static func made(_ held: MutRef<Part.Held>) -> MutRef<Part.Target> {
        held.crossed(Part.made, Part.back)
    }

    public static func back(_ target: MutRef<Part.Target>) -> MutRef<Part.Held> {
        target.crossed(Part.back, Part.made)
    }
}

/// A tuple, each part made by its recaster.
public struct TupleRecaster<each Part: Recaster>: Recaster {
    public typealias Held = (repeat (each Part).Held)
    public typealias Target = (repeat (each Part).Target)

    public static func made(_ held: Held) -> Target { (repeat (each Part).made(each held)) }

    public static func back(_ target: Target) -> Held { (repeat (each Part).back(each target)) }
}

/// `Glue`'s glue of a value of `Through.Target`, which `Through` makes back one of `Glue`'s: what
/// a recasting witness hands the impl's, which takes the glue of its own type.
public enum RecastGlueThrough<Glue: DropGlue, Through: Recaster>: DropGlue
where Through.Held == Glue.Value {
    public typealias Value = Through.Target

    public static func drop(_ value: Through.Target) throws(Panic) {
        try Glue.drop(Through.back(value))
    }
}

extension MutRef {
    /// This place as one of `Other`: what reads it reads the value made by `toward`, and what
    /// writes it writes the value made back by `back`, an object of the runtime's taken in place.
    public func crossed<Other>(
        _ toward: @escaping (T) -> Other, _ back: @escaping (Other) -> T
    ) -> MutRef<Other> {
        let source = self
        guard let exchange else {
            return MutRef<Other>(
                get: { toward(source.value) },
                set: { (written: Other) in source.value = back(written) })
        }
        return MutRef<Other>(
            get: { toward(source.value) },
            set: { (written: Other) in source.value = back(written) },
            exchange: { (written: Other) in toward(exchange(back(written))) })
    }
}

extension MutRef {
    /// This place read out made by `toward` for `body`, and written back made by `back` as it
    /// ends, however it ends: what `body` changes in place, as a vector it pushes to, which
    /// `toward` makes a new value of, is the place's as Rust's `&mut` leaves it.
    public func lent<Other, Given>(
        _ toward: (T) -> Other, _ back: (Other) -> T,
        _ body: (MutRef<Other>) throws(Panic) -> Given
    ) throws(Panic) -> Given {
        var held = toward(value)
        defer { value = back(held) }
        return try body(MutRef<Other>(get: { held }, set: { held = $0 }))
    }
}

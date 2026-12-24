// What makes a value one side of a call holds one of the type the other side holds, and back,
// as a type: what a witness handed as a metatype converts by, where Swift's cast does not make
// the one the other, as `Vec<Any>` and `Vec<V>`. A recaster is a leaf, the same type, a cast, or
// one of a type that holds values made around the recaster of what it holds
// (`RecastingWitnesses.swift`, `docs/swift-runtime.md`).

/// What makes a value of `Held` one of `Target`, and back, and the same of a value in a place
/// both sides reach, each object of the runtime's in it made a view of the other's that makes
/// each of its changes that one's too (`Placing.swift`).
public protocol Recaster {
    associatedtype Held
    associatedtype Target
    static func made(_ held: Held) -> Target
    static func back(_ target: Target) -> Held
    static func placed(_ held: Held) -> Target
    static func placedBack(_ target: Target) -> Held
}

/// A value of a type both sides hold alike, made as itself.
public enum SameRecaster<Value>: Recaster {
    public typealias Held = Value
    public typealias Target = Value

    @inlinable
    public static func made(_ held: Value) -> Value { held }

    @inlinable
    public static func back(_ target: Value) -> Value { target }

    @inlinable
    public static func placed(_ held: Value) -> Value { held }

    @inlinable
    public static func placedBack(_ target: Value) -> Value { target }
}

/// Two types Swift's cast makes each of the other: `Any` and what it holds, or tuples, optionals
/// and arrays of such parts.
public enum CastRecaster<Held, Target>: Recaster {
    @inlinable
    public static func made(_ held: Held) -> Target { castOrAbort(held, Target.self, "Target") }

    @inlinable
    public static func back(_ target: Target) -> Held { castOrAbort(target, Held.self, "Held") }

    @inlinable
    public static func placed(_ held: Held) -> Target { castOrAbort(held, Target.self, "Target") }

    @inlinable
    public static func placedBack(_ target: Target) -> Held { castOrAbort(target, Held.self, "Held") }
}

/// `Inverted` the other way.
public enum InverseRecaster<Inverted: Recaster>: Recaster {
    public typealias Held = Inverted.Target
    public typealias Target = Inverted.Held

    @inlinable
    public static func made(_ held: Inverted.Target) -> Inverted.Held { Inverted.back(held) }

    @inlinable
    public static func back(_ target: Inverted.Held) -> Inverted.Target { Inverted.made(target) }

    @inlinable
    public static func placed(_ held: Inverted.Target) -> Inverted.Held { Inverted.placedBack(held) }

    @inlinable
    public static func placedBack(_ target: Inverted.Held) -> Inverted.Target { Inverted.placed(target) }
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

    @inlinable
    public static func placed(_ held: First.Held) -> Second.Target { Second.placed(First.placed(held)) }

    @inlinable
    public static func placedBack(_ target: Second.Target) -> First.Held {
        First.placedBack(Second.placedBack(target))
    }
}

/// A Swift optional, what it holds made by `Part`.
public enum OptionalRecaster<Part: Recaster>: Recaster {
    public typealias Held = Part.Held?
    public typealias Target = Part.Target?

    public static func made(_ held: Part.Held?) -> Part.Target? { held.map(Part.made) }

    public static func back(_ target: Part.Target?) -> Part.Held? { target.map(Part.back) }

    public static func placed(_ held: Part.Held?) -> Part.Target? { held.map(Part.placed) }

    public static func placedBack(_ target: Part.Target?) -> Part.Held? { target.map(Part.placedBack) }
}

/// A Swift array, each element made by `Part`.
public enum ArrayRecaster<Part: Recaster>: Recaster {
    public typealias Held = [Part.Held]
    public typealias Target = [Part.Target]

    public static func made(_ held: [Part.Held]) -> [Part.Target] { held.map(Part.made) }

    public static func back(_ target: [Part.Target]) -> [Part.Held] { target.map(Part.back) }

    public static func placed(_ held: [Part.Held]) -> [Part.Target] { held.map(Part.placed) }

    public static func placedBack(_ target: [Part.Target]) -> [Part.Held] { target.map(Part.placedBack) }
}

/// A vector, made again of each element made by `Part`.
public enum VecRecaster<Part: Recaster>: Recaster {
    public typealias Held = Vec<Part.Held>
    public typealias Target = Vec<Part.Target>

    public static func made(_ held: Vec<Part.Held>) -> Vec<Part.Target> { held.crossed(Part.made) }

    public static func back(_ target: Vec<Part.Target>) -> Vec<Part.Held> { target.crossed(Part.back) }

    public static func placed(_ held: Vec<Part.Held>) -> Vec<Part.Target> {
        held.placed(Part.placed, Part.back)
    }

    public static func placedBack(_ target: Vec<Part.Target>) -> Vec<Part.Held> {
        target.placed(Part.placedBack, Part.made)
    }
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

    public static func placed(_ held: VecDeque<Part.Held>) -> VecDeque<Part.Target> {
        held.placed(Part.placed, Part.back)
    }

    public static func placedBack(_ target: VecDeque<Part.Target>) -> VecDeque<Part.Held> {
        target.placed(Part.placedBack, Part.made)
    }
}

/// A box, made again around what it holds made by `Part`.
public enum BoxRecaster<Part: Recaster>: Recaster {
    public typealias Held = Box<Part.Held>
    public typealias Target = Box<Part.Target>

    public static func made(_ held: Box<Part.Held>) -> Box<Part.Target> { held.crossed(Part.made) }

    public static func back(_ target: Box<Part.Target>) -> Box<Part.Held> { target.crossed(Part.back) }

    public static func placed(_ held: Box<Part.Held>) -> Box<Part.Target> {
        held.placed(Part.placed, Part.back)
    }

    public static func placedBack(_ target: Box<Part.Target>) -> Box<Part.Held> {
        target.placed(Part.placedBack, Part.made)
    }
}

/// A result, what it holds either way made by `Ok` or `Err`.
public enum ResultRecaster<Ok: Recaster, Err: Recaster>: Recaster {
    public typealias Held = RustResult<Ok.Held, Err.Held>
    public typealias Target = RustResult<Ok.Target, Err.Target>

    public static func made(_ held: Held) -> Target { held.map(Ok.made).mapErr(Err.made) }

    public static func back(_ target: Target) -> Held { target.map(Ok.back).mapErr(Err.back) }

    public static func placed(_ held: Held) -> Target { held.map(Ok.placed).mapErr(Err.placed) }

    public static func placedBack(_ target: Target) -> Held {
        target.map(Ok.placedBack).mapErr(Err.placedBack)
    }
}

/// A `Cow`, what it borrows made by `Lent` and what it owns by `Owned`.
public enum CowRecaster<Lent: Recaster, Owned: Recaster>: Recaster {
    public typealias Held = Cow<Lent.Held, Owned.Held>
    public typealias Target = Cow<Lent.Target, Owned.Target>

    public static func made(_ held: Held) -> Target { held.crossed(Lent.made, Owned.made) }

    public static func back(_ target: Target) -> Held { target.crossed(Lent.back, Owned.back) }

    public static func placed(_ held: Held) -> Target { held.crossed(Lent.placed, Owned.placed) }

    public static func placedBack(_ target: Target) -> Held {
        target.crossed(Lent.placedBack, Owned.placedBack)
    }
}

/// A window of a slice that generic code holds as the `MutRef` of its run, and that code naming
/// its elements holds as its `MutSlice`: the same window either way.
public enum LentSliceRecaster<Element>: Recaster {
    public typealias Held = MutRef<ArraySlice<Element>>
    public typealias Target = MutSlice<Element>

    public static func made(_ held: Held) -> Target { MutSlice(slice: held) }

    public static func back(_ target: Target) -> Held { target.genericPlace }

    public static func placed(_ held: Held) -> Target { made(held) }

    public static func placedBack(_ target: Target) -> Held { back(target) }
}

/// A `&mut`, the same place read made by `Part` as a value in a place, whose objects are views of
/// the place's, and written made back.
public enum MutRefRecaster<Part: Recaster>: Recaster {
    public typealias Held = MutRef<Part.Held>
    public typealias Target = MutRef<Part.Target>

    public static func made(_ held: MutRef<Part.Held>) -> MutRef<Part.Target> {
        held.crossed(Part.placed, Part.back)
    }

    public static func back(_ target: MutRef<Part.Target>) -> MutRef<Part.Held> {
        target.crossed(Part.placedBack, Part.made)
    }

    public static func placed(_ held: MutRef<Part.Held>) -> MutRef<Part.Target> { made(held) }

    public static func placedBack(_ target: MutRef<Part.Target>) -> MutRef<Part.Held> { back(target) }
}

/// A tuple, each part made by its recaster.
public struct TupleRecaster<each Part: Recaster>: Recaster {
    public typealias Held = (repeat (each Part).Held)
    public typealias Target = (repeat (each Part).Target)

    public static func made(_ held: Held) -> Target { (repeat (each Part).made(each held)) }

    public static func back(_ target: Target) -> Held { (repeat (each Part).back(each target)) }

    public static func placed(_ held: Held) -> Target { (repeat (each Part).placed(each held)) }

    public static func placedBack(_ target: Target) -> Held {
        (repeat (each Part).placedBack(each target))
    }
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
        _ toward: @escaping (Element) -> Other, _ back: @escaping (Other) -> Element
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
        _ toward: (Element) -> Other, _ back: (Other) -> Element,
        _ body: (MutRef<Other>) throws(Panic) -> Given
    ) throws(Panic) -> Given {
        var held = toward(value)
        defer { value = back(held) }
        return try body(MutRef<Other>(get: { held }, set: { value in held = value }))
    }
}

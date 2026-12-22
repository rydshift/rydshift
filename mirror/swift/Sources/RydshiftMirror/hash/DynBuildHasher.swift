// A trait object of `BuildHasher`: the hasher the value it was made of makes, by that value's
// impl, and the value's glue where the object owns it.

public struct DynBuildHasher<Hashed>: PlacedObject {
    public var placeAddress: PlaceAddress?
    let build: () throws(Panic) -> Hashed
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Building: BuildHasherWitness>(
        _ value: Building.Value, _ building: Building.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) where Building.Hashing.Value == Hashed {
        build = { () throws(Panic) in try Building.buildHasher(value) }
        self.glue = glue
        self.layout = layout
    }

    public func drop() throws(Panic) {
        try glue()
    }

    /// The object's own `BuildHasher`, whose hasher's impl is `Hashing`.
    public enum BuildHasher<Hashing: HasherWitness>: BuildHasherWitness where Hashing.Value == Hashed {
        public typealias Value = DynBuildHasher<Hashed>

        public static func buildHasher(_ state: DynBuildHasher<Hashed>) throws(Panic) -> Hashed {
            try state.build()
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

/// The `BuildHasher` of a trait object of the program's whose trait has it as a supertrait
/// (`lang/ObjectViews.swift`).
public enum ViewedBuildHasher<View: ObjectView, Inner: BuildHasherWitness>: BuildHasherWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Hashing = Inner.Hashing

    public static func buildHasher(_ state: Value) throws(Panic) -> Inner.Hashing.Value {
        try Inner.buildHasher(View.view(state))
    }
}

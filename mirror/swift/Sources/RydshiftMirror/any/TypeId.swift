// `Any` as a witness, and `TypeId`, the identity of a type.

/// `any::TypeId`: the identity of a type, as the text the compiler writes of it, which names each
/// type of the program apart. Rust's is a hash a program can only compare: its `Debug`, its order
/// and its `Hash` follow from the hash and are not had here.
public struct TypeId: Equatable {
    let identity: Str

    public init(_ identity: Str) {
        self.identity = identity
    }

    public typealias Clone = Copied<TypeId>
    public typealias Copy = Copied<TypeId>
    public typealias PartialEq = Primitive<TypeId>
}

/// `Any` of `Value`: the identity of its type.
public protocol AnyWitness {
    associatedtype Value
    static func typeId() -> TypeId
}

/// `impl<T: 'static + ?Sized> Any for T` of a type the program names, whose identity `Identity`
/// gives.
public enum Identified<Held, Identity: TypeName>: AnyWitness {
    public typealias Value = Held

    public static func typeId() -> TypeId { TypeId(Identity.name()) }
}

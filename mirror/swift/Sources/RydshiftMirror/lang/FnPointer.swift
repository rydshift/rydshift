import Synchronization

/// A function pointer: the function it calls, and the address Rust compares and casts it by. Swift
/// wraps a function value anew in a thunk wherever generic code holds it, so the address is held
/// beside the function, made once where a function item or a closure is made a pointer.
public struct FnPointer<Function> {
    public let address: Swift.UInt
    public let function: Function

    public init(_ address: Swift.UInt, _ function: Function) {
        self.address = address
        self.function = function
    }

    /// This pointer, at the function type `adapt` makes of its function, at the same address:
    /// the same function as another side holds it.
    public func adapted<Other>(_ adapt: (Function) -> Other) -> FnPointer<Other> {
        FnPointer<Other>(address, adapt(function))
    }
}

/// What names one function a pointer is made of: the item or closure, and the types it is
/// instantiated at, by the identity of each.
struct FnInstance: Hashable {
    let item: Swift.String
    let types: [ObjectIdentifier]
}

/// The address of each function a pointer is made of, nonzero as a Rust function pointer is, one
/// per function: a function made a pointer twice is the same pointer.
public enum FnAddresses {
    private static let held = Synchronization.Mutex<(addresses: [FnInstance: Swift.UInt], next: Swift.UInt)>(
        (addresses: [:], next: 0x1000)
    )

    /// Records that generic code holds the function of the pointer at `address` as the value
    /// whose own address, where the caller reads it, is `held`: the pointer it gives back.
    public static func lent(_ address: Swift.UInt, as held: Swift.UInt) {
        let instance = FnInstance(item: "held \(held)", types: [])
        Self.held.withLock { (state: inout (addresses: [FnInstance: Swift.UInt], next: Swift.UInt)) in
            state.addresses[instance] = address
        }
    }

    /// The address of the pointer generic code gives back as the value whose own address, where
    /// the caller reads it, is `held`: the one it was lent as, or one of its own.
    public static func given(_ held: Swift.UInt) -> Swift.UInt {
        let instance = FnInstance(item: "held \(held)", types: [])
        return Self.held.withLock { (state: inout (addresses: [FnInstance: Swift.UInt], next: Swift.UInt)) in
            if let known = state.addresses[instance] {
                return known
            }
            let address = state.next
            state.next += 0x10
            state.addresses[instance] = address
            return address
        }
    }

    /// The address of the function `item` names, at `types`.
    public static func address(_ item: Swift.String, _ types: [Any.Type]) -> Swift.UInt {
        let instance = FnInstance(item: item, types: types.map { (type: Any.Type) in ObjectIdentifier(type) })
        return held.withLock { (state: inout (addresses: [FnInstance: Swift.UInt], next: Swift.UInt)) in
            if let known = state.addresses[instance] {
                return known
            }
            let address = state.next
            state.next += 0x10
            state.addresses[instance] = address
            return address
        }
    }
}

/// The standard library's impls for a function pointer, which compare, order, hash and write it by
/// its address.
public enum FnPointerImpls<Function>: PartialEqWitness, PartialOrdWitness, OrdWitness, HashWitness, PointerWitness,
    DebugWitness
{
    public typealias Value = FnPointer<Function>
    public typealias Other = FnPointer<Function>
    public typealias Comparing = FnPointerImpls<Function>

    public static var isEq: Swift.Bool { true }

    public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        value.address == other.address
    }

    public static func partialCmp(_ value: Value, _ other: Value, at location: Location) throws(Panic) -> Ordering? {
        Ordering.of(value.address, other.address)
    }

    public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
        Ordering.of(value.address, other.address)
    }

    public static func hash<State, Hashing: HasherWitness>(
        _ value: Value, _ state: MutRef<State>, _ hashing: Hashing.Type
    ) throws(Panic) where Hashing.Value == State {
        try Hashing.writeUsize(state, value.address)
    }

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try formatter.pointer(value.address)
    }
}

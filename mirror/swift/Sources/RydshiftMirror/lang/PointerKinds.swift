/// What a raw pointer of one type is held as: `Pointer?`.
public protocol PointerKind {
    associatedtype Pointer
}

/// A pointer kind whose pointers have addresses, which Rust compares, orders and hashes them by,
/// with the metadata of a wide pointer after the address.
public protocol AddressedPointer: PointerKind {
    static func address(_ pointer: Pointer?) -> Swift.UInt
    static func extent(_ pointer: Pointer?) -> Swift.UInt?
    static func same(_ pointer: Pointer?, _ other: Pointer?) -> Swift.Bool
    /// `fmt::Pointer`, which is the pointer's `Debug` too.
    static func fmt(_ pointer: Pointer?, _ formatter: Formatter) throws(Panic) -> FmtResult
}

extension AddressedPointer {
    @inlinable public static func extent(_ pointer: Pointer?) -> Swift.UInt? { nil }

    public static func fmt(_ pointer: Pointer?, _ formatter: Formatter) throws(Panic) -> FmtResult {
        guard let extent = extent(pointer) else { return try formatter.pointer(address(pointer)) }
        return try formatter.lengthPointer(address(pointer), extent)
    }

    @inlinable public static func same(_ pointer: Pointer?, _ other: Pointer?) -> Swift.Bool {
        key(pointer) == key(other)
    }

    /// What Rust orders the pointer by: its address, then its metadata.
    @inlinable public static func key(_ pointer: Pointer?) -> PointerKey {
        PointerKey(address: address(pointer), extent: extent(pointer) ?? 0)
    }
}

/// A pointer's address and metadata, in the order Rust compares them.
public struct PointerKey: Comparable, Sendable {
    public let address: Swift.UInt
    public let extent: Swift.UInt

    @inlinable public init(address: Swift.UInt, extent: Swift.UInt) {
        self.address = address
        self.extent = extent
    }

    @inlinable public static func < (lhs: PointerKey, rhs: PointerKey) -> Swift.Bool {
        (lhs.address, lhs.extent) < (rhs.address, rhs.extent)
    }
}

extension RawPointers {
    /// The address of an object, 0 for `nil`: where the island has it, of one of an island's own.
    @inlinable public static func objectAddress(_ object: AnyObject?) -> Swift.UInt {
        guard let object else { return 0 }
        if let placed = PlacedObjects.address(object) { return placed }
        return Swift.UInt(bitPattern: Unmanaged<AnyObject>.passUnretained(object).toOpaque())
    }

    /// Pointers to an object of the runtime's, each the object: its address is the object's.
    public enum Objects<Element: AnyObject>: AddressedPointer {
        public typealias Pointer = Element

        @inlinable public static func address(_ pointer: Element?) -> Swift.UInt { objectAddress(pointer) }

        @inlinable public static func same(_ pointer: Element?, _ other: Element?) -> Swift.Bool {
            pointer === other
        }

        /// The pointer erased to `*const ()`: the object.
        @inlinable public static func erased(_ pointer: Element?) -> AnyObject? { pointer }

        /// A pointer erased to `*const ()` cast back, the object it was made of.
        public static func unerased(_ pointer: AnyObject?) -> Element? {
            guard let pointer else { return nil }
            guard let object = pointer as? Element else { mismatched() }
            return object
        }
    }

    /// Pointers to a value that stays in an island, each the `MutRef` of the value the program
    /// holds by its handle: its address is the island's.
    public enum Kept<Element: IslandPlaced>: AddressedPointer {
        public typealias Pointer = MutRef<Element>

        @inlinable public static func address(_ pointer: MutRef<Element>?) -> Swift.UInt {
            pointer?.value._handle.placedAddress ?? 0
        }

        @inlinable public static func extent(_ pointer: MutRef<Element>?) -> Swift.UInt? {
            pointer?.value._handle.placedExtent
        }

        /// The pointer erased to `*const ()`, which keeps its address beside it.
        public static func erased(_ pointer: MutRef<Element>?) -> AnyObject? {
            guard let pointer else { return nil }
            return Placement(pointer, address: address(pointer))
        }

        /// A pointer erased to `*const ()` cast back, the one it was made of.
        public static func unerased(_ pointer: AnyObject?) -> MutRef<Element>? {
            guard let pointer else { return nil }
            guard let placement = pointer as? Placement, let kept = placement.pointer as? MutRef<Element> else {
                mismatched()
            }
            return kept
        }
    }

    /// Pointers erased to `*const ()`, each the object a pointer to one was, or what keeps a
    /// pointer to a value an island keeps beside the island's address of it.
    public enum Erased: AddressedPointer {
        public typealias Pointer = AnyObject

        public static func address(_ pointer: AnyObject?) -> Swift.UInt {
            if let placement = pointer as? Placement { return placement.address }
            return objectAddress(pointer)
        }

        /// Any pointer cast to a pointer to an object, the object it was made of.
        public static func unerased<Element>(_ pointer: AnyObject?, as _: Element.Type) -> Element? {
            guard let pointer else { return nil }
            guard let object = pointer as? Element else { mismatched() }
            return object
        }
    }

    /// Pointers to a value Swift holds by value, which have no address.
    public enum Unaddressed<Pointer>: PointerKind {}

    /// A pointer to a value an island keeps, erased to `*const ()`.
    public final class Placement {
        public let pointer: Any
        public let address: Swift.UInt

        init(_ pointer: Any, address: Swift.UInt) {
            self.pointer = pointer
            self.address = address
        }
    }

    static func mismatched() -> Never {
        fatalError("rydshift: a pointer erased to `*const ()` cast to a pointer to another type than it was made of, which Swift holds no other way")
    }
}

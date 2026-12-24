/// Where a place Swift holds by value lies, as the address Rust gives it: `offset` bytes into
/// storage the runtime reserves for the variable, or the allocation, the place is a part of.
/// The storage is as large as what it stands for, so no other place's address falls in it.
public struct PlaceAddress {
    public let storage: AnyObject
    public let offset: Swift.UInt
    /// Where the storage lies where it is no object's: a box of a zero-sized value, at its
    /// alignment, as Rust's is.
    public let dangling: Swift.UInt?

    @inlinable public init(_ storage: AnyObject, offset: Swift.UInt = 0, dangling: Swift.UInt? = nil) {
        self.storage = storage
        self.offset = offset
        self.dangling = dangling
    }

    /// The address Rust compares, orders and hashes a pointer to the place by.
    @inlinable public var address: Swift.UInt {
        (dangling ?? RawPointers.objectAddress(storage)) &+ offset
    }

    /// Where a part of the place lies, `offset` bytes into it.
    @inlinable public func at(_ offset: Swift.UInt) -> PlaceAddress {
        PlaceAddress(storage, offset: self.offset &+ offset, dangling: dangling)
    }
}

extension RawPointers {
    /// The storage of a variable of `size` bytes that a pointer is made of a place of.
    public static func storage(_ size: Swift.Int) -> PlaceAddress {
        PlaceAddress(ManagedBuffer<Void, Swift.UInt8>.create(minimumCapacity: size) { _ in () })
    }

    /// `text` as the reference to a value of a type parameter that generic code takes: it lies where
    /// its first byte does, or, where it has none, at the alignment of a byte.
    public static func placedText(_ text: Str) -> MutRef<Str> {
        fixed(text, at: place(of: text))
    }

    /// The bytes of `text` as the same.
    public static func placedBytes(_ text: Str) -> MutRef<ArraySlice<Swift.UInt8>> {
        fixed(text.bytes, at: place(of: text))
    }

    /// Where `text` lies: where its first byte does, or, where it has none, at the alignment of a
    /// byte.
    static func place(of text: Str) -> PlaceAddress {
        let kept = ManagedBuffer<Str, Swift.UInt8>.create(minimumCapacity: 0) { _ in text }
        return PlaceAddress(kept, dangling: text.placedAt ?? 1)
    }

    /// Pointers to a value Swift holds by value, each the `MutRef` of the place it was made of,
    /// which keeps where that place lies.
    public enum Valued<Element>: AddressedPointer {
        public typealias Pointer = MutRef<Element>

        public static func address(_ pointer: MutRef<Element>?) -> Swift.UInt {
            guard let pointer else { return 0 }
            guard let placed = pointer.placeAddress else { unaddressed() }
            return placed.address
        }

        /// The pointer erased to `*const ()`, which keeps its address beside it.
        public static func erased(_ pointer: MutRef<Element>?) -> AnyObject? {
            guard let pointer else { return nil }
            return Placement(pointer, address: address(pointer))
        }

        /// A pointer erased to `*const ()` cast back, the one it was made of.
        public static func unerased(_ pointer: AnyObject?) -> MutRef<Element>? {
            guard let pointer else { return nil }
            guard let placement = pointer as? Placement, let placed = placement.pointer as? MutRef<Element>
            else { mismatched() }
            return placed
        }
    }

    /// Pointers to a trait object of the crate's, each the `MutRef` of the object, which keeps
    /// where the value it was made of lies, and its vtable, which Rust compares a wide pointer by
    /// after that.
    public enum Dynamic<Object>: AddressedPointer {
        public typealias Pointer = MutRef<Object>

        public static func address(_ pointer: MutRef<Object>?) -> Swift.UInt {
            guard let pointer else { return 0 }
            guard let placed = placeAddress(dynamic: pointer) else { unaddressed() }
            return placed.address
        }

        public static func extent(_ pointer: MutRef<Object>?) -> Swift.UInt? {
            guard let pointer else { return 0 }
            return vtable(ofObject: pointer.value)
        }

        public static func fmt(_ pointer: MutRef<Object>?, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.objectPointer(address(pointer), extent(pointer) ?? 0)
        }

        /// The pointer erased to `*const ()`, which keeps its address beside it.
        public static func erased(_ pointer: MutRef<Object>?) -> AnyObject? {
            guard let pointer else { return nil }
            return Placement(pointer, address: address(pointer))
        }

        /// A pointer erased to `*const ()` cast back, the one it was made of.
        public static func unerased(_ pointer: AnyObject?) -> MutRef<Object>? {
            guard let pointer else { return nil }
            guard let placement = pointer as? Placement, let object = placement.pointer as? MutRef<Object>
            else { mismatched() }
            return object
        }
    }

    static func unaddressed() -> Never {
        fatalError("rydshift: the address of a pointer to a value Swift holds by value, made by a crate that reads no address of such a pointer")
    }
}

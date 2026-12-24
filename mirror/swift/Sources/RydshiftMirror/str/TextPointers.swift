// Pointers to text, each the `MutRef` of the text: it lies where its first byte does, or, where
// it has none, at the alignment of a byte, beside its length.

extension RawPointers {
    /// Pointers to text.
    public enum Text: AddressedPointer {
        public typealias Pointer = MutRef<Str>

        public static func address(_ pointer: MutRef<Str>?) -> Swift.UInt {
            guard let pointer else { return 0 }
            return pointer.value.placedAt ?? 1
        }

        @inlinable public static func extent(_ pointer: MutRef<Str>?) -> Swift.UInt? {
            pointer.map { (text: MutRef<Str>) in text.value.len }
        }

        /// The pointer erased to `*const ()`, which keeps its address beside it.
        public static func erased(_ pointer: MutRef<Str>?) -> AnyObject? {
            guard let pointer else { return nil }
            return Placement(pointer, address: address(pointer))
        }

        /// A pointer erased to `*const ()` cast back, the one it was made of.
        public static func unerased(_ pointer: AnyObject?) -> MutRef<Str>? {
            guard let pointer else { return nil }
            guard let placement = pointer as? Placement, let text = placement.pointer as? MutRef<Str>
            else { mismatched() }
            return text
        }

        /// `pointer as *mut Outer`, where `Outer` is a struct that holds the text in its last
        /// field beside fields that take no bytes: the text's place read as the struct `made`
        /// around it and written as the `field` that holds it, which lies where its first byte
        /// does.
        public static func wrapped<Outer>(
            _ pointer: MutRef<Str>?, in made: @escaping (Str) -> Outer,
            field: @escaping (Outer) -> Str
        ) -> MutRef<Outer>? {
            guard let pointer else { return nil }
            return MutRef(
                read: { made(pointer.value) }, write: { pointer.value = field($0) },
                exchange: nil, placeAddress: RawPointers.place(of: pointer.value))
        }
    }

    /// `as_ptr` and `as_mut_ptr` of text, handed the pointer to it: the place of its first byte,
    /// which lies where the text does. A byte written there is written to the text, which Rust
    /// keeps valid UTF-8.
    public static func textFirstByte(_ pointer: MutRef<Str>?) -> MutRef<Swift.UInt8>? {
        guard let pointer else { return nil }
        return MutRef(
            read: {
                guard let first = pointer.value.bytes.first else { noByte() }
                return first
            },
            write: { (byte: Swift.UInt8) in
                var bytes = Array(pointer.value.bytes)
                guard !bytes.isEmpty else { noByte() }
                bytes[0] = byte
                pointer.value = Str(bytes: bytes[...])
            },
            exchange: nil, placeAddress: RawPointers.place(of: pointer.value))
    }

    static func noByte() -> Never {
        fatalError("rydshift: a byte reached through the pointer of empty text, which points at none")
    }
}

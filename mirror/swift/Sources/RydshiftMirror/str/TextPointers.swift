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
    }
}

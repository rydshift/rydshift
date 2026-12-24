// Pointers to a slice of values Swift holds by value, each the `MutSlice` of its elements where
// the crate reads their address: the address of the first, each element `Kind`'s size past the
// one before, beside the slice's length.

extension RawPointers {
    /// Pointers to a slice whose elements lie as `Kind` lays them out.
    public enum Elements<Element, Kind: TypeLayoutKind>: AddressedPointer {
        public typealias Pointer = MutSlice<Element>

        public static func address(_ pointer: MutSlice<Element>?) -> Swift.UInt {
            guard let pointer else { return 0 }
            return pointer.address(ElementRow(Kind.rust))
        }

        @inlinable public static func extent(_ pointer: MutSlice<Element>?) -> Swift.UInt? {
            pointer.map { (slice: MutSlice<Element>) in Swift.UInt(slice.count) }
        }

        /// `as_ptr`: the place of the first element, or where it would lie where there is none.
        public static func first(_ slice: MutSlice<Element>) -> MutRef<Element> {
            RawPointers.elementsPointer(slice.laidOut(ElementRow(Kind.rust)))
        }

        /// The pointer erased to `*const ()`, which keeps where the first element lies beside it.
        public static func erased(_ pointer: MutSlice<Element>?) -> AnyObject? {
            guard let pointer else { return nil }
            return Placement(pointer, address: address(pointer))
        }

        /// `pointer as *mut Outer`, where `Outer` is a struct that holds the slice in its last
        /// field beside fields that take no bytes: the elements read as the struct `made` around
        /// them and written as the `field` that holds them, where they are, which lies where the
        /// first element does.
        public static func wrapped<Outer>(
            _ pointer: MutSlice<Element>?, in made: @escaping (ArraySlice<Element>) -> Outer,
            field: @escaping (Outer) -> ArraySlice<Element>
        ) -> MutRef<Outer>? {
            guard let pointer else { return nil }
            let elements = pointer.laidOut(ElementRow(Kind.rust)).lent
            return MutRef(
                read: { made(elements.value) }, write: { elements.value = field($0) },
                exchange: nil, placeAddress: elements.placeAddress)
        }
    }

    /// `fmt::Pointer` of a reference to a slice that keeps where its elements lie.
    public enum SliceReferenced<Element, Kind: TypeLayoutKind>: PointerWitness {
        public typealias Value = MutSlice<Element>

        public static func fmt(_ value: MutSlice<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.lengthPointer(value.address(ElementRow(Kind.rust)), Swift.UInt(value.count))
        }
    }
}

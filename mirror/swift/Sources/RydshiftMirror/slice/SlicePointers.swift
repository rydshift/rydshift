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
    }

    /// `fmt::Pointer` of a reference to a slice that keeps where its elements lie.
    public enum SliceReferenced<Element, Kind: TypeLayoutKind>: PointerWitness {
        public typealias Value = MutSlice<Element>

        public static func fmt(_ value: MutSlice<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.lengthPointer(value.address(ElementRow(Kind.rust)), Swift.UInt(value.count))
        }
    }
}

/// What a pointer to a pointee carries beside its address, as its `fmt::Pointer` writes it.
public protocol PointeeMetadata {
    associatedtype Pointee
    static func fmt(_ pointee: Pointee, at address: Swift.UInt, _ formatter: Formatter) throws(Panic) -> FmtResult
}

extension RawPointers {
    /// A pointee whose size its type gives: the address alone.
    public enum SizedPointee<Pointee>: PointeeMetadata {
        public static func fmt(_: Pointee, at address: Swift.UInt, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.pointer(address)
        }
    }

    /// A trait object of the crate's, beside its vtable.
    public enum ObjectPointee<Pointee>: PointeeMetadata {
        public static func fmt(
            _ pointee: Pointee, at address: Swift.UInt, _ formatter: Formatter
        ) throws(Panic) -> FmtResult {
            try formatter.objectPointer(address, vtable(ofObject: pointee))
        }
    }

    /// A slice, beside its length.
    public enum SlicePointee<Element>: PointeeMetadata {
        public static func fmt(
            _ pointee: ArraySlice<Element>, at address: Swift.UInt, _ formatter: Formatter
        ) throws(Panic) -> FmtResult {
            try formatter.lengthPointer(address, Swift.UInt(pointee.count))
        }
    }

    /// Text, beside its length in bytes.
    public enum StrPointee: PointeeMetadata {
        public static func fmt(_ pointee: Str, at address: Swift.UInt, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.lengthPointer(address, pointee.len)
        }
    }

    /// `fmt::Pointer` of a `Box`: where what it holds lies.
    public enum Boxed<Held: PointeeMetadata>: PointerWitness {
        public static func fmt(_ value: Box<Held.Pointee>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, at: value.lying.address, formatter)
        }
    }

    /// `fmt::Pointer` of an `Rc` or an `Arc`: where the value lies, which its clones share.
    public enum Counted<Held: PointeeMetadata>: PointerWitness {
        public static func fmt(_ value: Rc<Held.Pointee>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, at: value.lying.address, formatter)
        }
    }
}

extension Box {
    /// Where the value lies: an object of the runtime's where it is, a trait object where what it
    /// was made of does, and any other in the box.
    var lying: PlaceAddress {
        let held = value
        if Subject.self is AnyClass { return PlaceAddress(held as AnyObject) }
        return RawPointers.placeAddress(ofObject: held) ?? PlaceAddress(placing?.source ?? self)
    }
}

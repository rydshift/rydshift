/// What a pointer to a pointee carries beside its address, as its `fmt::Pointer` writes it.
public protocol PointeeMetadata {
    associatedtype Pointee
    static func fmt(_ pointee: Pointee, at address: Swift.UInt, _ formatter: Formatter) throws(Panic) -> FmtResult
}

/// A box that lies at its alignment where it holds a zero-sized value.
public protocol DanglingBox: AnyObject {
    var dangling: Swift.UInt? { get }
    /// The address of the vtable of the trait object it is, where it is one of a callable.
    var vtable: Swift.UInt { get }
}

extension Owning: DanglingBox {}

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

    /// A trait object of the standard library's, a value of Swift's, beside its vtable: one for
    /// each type it is made of, as Rust's is for each impl.
    public enum StdObjectPointee<Pointee>: PointeeMetadata {
        public static func fmt(
            _ pointee: Pointee, at address: Swift.UInt, _ formatter: Formatter
        ) throws(Panic) -> FmtResult {
            try formatter.objectPointer(address, Swift.UInt(bitPattern: ObjectIdentifier(type(of: pointee as Any))))
        }
    }

    /// A function of the standard library's callable traits, beside the vtable it was made a
    /// trait object with.
    public enum FunctionPointee<Pointee: DanglingBox>: PointeeMetadata {
        public static func fmt(
            _ pointee: Pointee, at address: Swift.UInt, _ formatter: Formatter
        ) throws(Panic) -> FmtResult {
            try formatter.objectPointer(address, pointee.vtable)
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

    /// `fmt::Pointer` of a box of a function: where the function lies, which a box of a
    /// zero-sized one gives at its alignment, beside the vtable it was made a trait object with.
    public enum BoxedFunction<Value: DanglingBox>: PointerWitness {
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.objectPointer(value.dangling ?? objectAddress(value), value.vtable)
        }
    }

    /// `callable` made a trait object of `trait`, of the type `Identity` gives the identity of: it
    /// is called through the vtable of that type and trait, the same for every value of the type.
    public static func callableObject<each Argument, Output, Identity: TypeIdentity>(
        _ callable: Owning<repeat each Argument, Output>, _: Identity.Type, _ trait: Swift.String
    ) -> Owning<repeat each Argument, Output> {
        let identity = Identity.id()
        callable.vtable = FnAddresses.address("vtable \(identity.low) \(identity.high) \(trait)", [])
        return callable
    }

    /// `fmt::Pointer` of a reference to text: where it lies (`Str.placedAt`), or, where its bytes
    /// have no storage, at the alignment of a byte, as Rust's empty string's does, beside its
    /// length in bytes.
    public enum TextReferenced: PointerWitness {
        public static func fmt(_ value: Str, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.lengthPointer(value.placedAt ?? 1, value.len)
        }
    }

    /// `boxed`, a box of a zero-sized value, lies at `align`.
    public static func dangling<Held>(_ boxed: Box<Held>, _ align: Swift.UInt) -> Box<Held> {
        boxed.dangling = align
        return boxed
    }

    /// `boxed`, made in generic code, lies at its value's alignment where `layout` says the value
    /// is zero-sized.
    public static func dangling<Held>(_ boxed: Box<Held>, layout: RustLayout) -> Box<Held> {
        if layout.size == 0 { boxed.dangling = Swift.UInt(layout.align) }
        return boxed
    }

    /// `boxed`, a box of a zero-sized function, lies at `align`.
    public static func dangling<each Argument, Output>(
        _ boxed: Owning<repeat each Argument, Output>, _ align: Swift.UInt
    ) -> Owning<repeat each Argument, Output> {
        boxed.dangling = align
        return boxed
    }

    /// `boxed`, a box of a function made in generic code, lies at its alignment where `layout` says
    /// the function is zero-sized.
    public static func dangling<each Argument, Output>(
        _ boxed: Owning<repeat each Argument, Output>, layout: RustLayout
    ) -> Owning<repeat each Argument, Output> {
        if layout.size == 0 { boxed.dangling = Swift.UInt(layout.align) }
        return boxed
    }

    /// Where what `owner` holds lies, which a pointer made of a place in it keeps: what its
    /// `fmt::Pointer` writes.
    public static func placeAddress<Held>(ofBox owner: Box<Held>) -> PlaceAddress? {
        owner.lying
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
        let owner = self.owner
        if let dangling = owner.dangling { return PlaceAddress(owner, dangling: dangling) }
        let held = value
        if Subject.self is AnyClass { return PlaceAddress(held as AnyObject) }
        if let object = RawPointers.placeAddress(ofObject: held) { return object }
        return PlaceAddress(owner, dangling: owner.home?.address)
    }
}

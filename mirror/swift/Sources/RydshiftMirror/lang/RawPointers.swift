/// Raw pointers: either pointer is what a `&mut` of what it points at is, or `nil`. One to a value
/// Swift holds by value is the `MutRef` of the place it was made of, so it reads what is written
/// there later; one to an object of the runtime's is the object. How a pointer has an address is
/// the kind of its type (`PointerKinds.swift`).
public enum RawPointers {
    /// `&*pointer`, which Rust's checks of undefined behavior refuse null, at `location`.
    public static func referenced<Pointer>(_ pointer: Pointer?, at location: Location) -> Pointer {
        guard let pointer else { Panics.raiseNonUnwinding("null reference produced", at: location) }
        return pointer
    }

    /// `pointer.is_null()`, of a pointer held as one that may be `nil` or as one that is not,
    /// which is what the elements of a slice are pointed at by.
    public static func isNull<Pointer>(_ pointer: Pointer?) -> Bool {
        pointer == nil
    }

    /// `*pointer` of a pointee not zero-sized, which those checks refuse null.
    public static func dereferenced<Pointer>(_ pointer: Pointer?, at location: Location) -> Pointer {
        guard let pointer else {
            Panics.raiseNonUnwinding("null pointer dereference occurred", at: location)
        }
        return pointer
    }

    /// `*pointer` of a pointee of `layout`, which those checks refuse null unless it is
    /// zero-sized: a type parameter's, which Swift holds by value.
    public static func dereferenced<Element>(
        _ pointer: MutRef<Element>?, layout: RustLayout, at location: Location
    ) -> MutRef<Element> {
        if pointer == nil, layout.size != 0 {
            Panics.raiseNonUnwinding("null pointer dereference occurred", at: location)
        }
        return place(pointer)
    }

    /// `*pointer` of a pointer to a value Swift holds by value, where nothing checks it. A null
    /// pointer reads a zero-sized value, as Rust defines; Rust leaves any other read through one
    /// undefined.
    public static func place<Element>(_ pointer: MutRef<Element>?) -> MutRef<Element> {
        if let pointer { return pointer }
        guard MemoryLayout<Element>.size == 0 else {
            fatalError("rydshift: a read through a null pointer, which Rust does not define")
        }
        let value = unsafeBitCast((), to: Element.self)
        return MutRef(get: { value }, set: { _ in })
    }

    /// A pointer to a value held by value that no place a later write reaches holds: one made of
    /// a shared reference, or of a place Rust never writes. Writing through it is undefined.
    public static func fixed<Element>(_ value: Element) -> MutRef<Element> {
        MutRef(
            get: { value },
            set: { _ in
                fatalError("rydshift: a write through a pointer made of a shared reference, or of a place Rust never writes, whose behavior Rust does not define")
            })
    }

    /// A pointer made of a shared reference to `value`, which lies at `address`.
    @inlinable public static func fixed<Element>(_ value: Element, at address: PlaceAddress?) -> MutRef<Element> {
        fixed(value).placed(at: address)
    }

    /// Where the place `pointer` points at lies, if it is not null and was made where it does.
    @inlinable public static func placeAddress<Element>(_ pointer: MutRef<Element>?) -> PlaceAddress? {
        pointer?.placeAddress
    }

    /// Where the value of the trait object `pointer` points at lies, if it was made of a place.
    @inlinable public static func placeAddress(ofObject pointer: Any?) -> PlaceAddress? {
        (pointer as? any DynamicLayout)?.placeAddress
    }

    /// Where the value of the trait object `pointer` points at lies, as the object says or else
    /// as the pointer was made.
    @inlinable public static func placeAddress<Object>(dynamic pointer: MutRef<Object>) -> PlaceAddress? {
        placeAddress(ofObject: pointer.value) ?? pointer.placeAddress
    }

    /// What stands for the vtable of the trait object `object`.
    @inlinable public static func vtable(ofObject object: Any) -> Swift.UInt {
        (object as? any DynamicLayout)?.rustVtable ?? 0
    }

    /// Where `address`'s part `offset` bytes into it lies.
    @inlinable public static func at(_ address: PlaceAddress?, _ offset: Swift.UInt) -> PlaceAddress? {
        address?.at(offset)
    }

    /// The `&mut ()` a pointer erased of its type reads and writes: the unit, which no write
    /// changes.
    public static func unit() -> MutRef<()> {
        MutRef(get: { () }, set: { _ in })
    }
}

extension RawPointers {
    /// `as_ref` of a pointer to a value Swift holds by value: the value it points at, if any.
    @inlinable public static func asRef<Element>(_ pointer: MutRef<Element>?) -> Element? {
        pointer?.value
    }

    /// `as_ref` of a pointer to a slice: a view of the elements it points at, if any.
    @inlinable public static func asRef<Element>(_ pointer: MutSlice<Element>?) -> ArraySlice<Element>? {
        pointer?.shared
    }

    /// `as_ref` of a pointer erased to `*const ()`: the unit, unless it is null.
    @inlinable public static func asRef(_ pointer: AnyObject?) -> ()? {
        pointer.map { _ in () }
    }
}

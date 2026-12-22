// A trait object knows the layout of the value it was made of, which `size_of_val` and
// `align_of_val` read of it: its type, unsized, has no size of its own.

/// A trait object, which carries the layout of the value it was made of.
public protocol DynamicLayout {
    func rustLayout() -> RustLayout
    /// The layout of the value the object was made of, where it was made of one: a value that is
    /// an object only where a program unsizes it has none until then.
    var madeLayout: RustLayout? { get }
    /// Where the value the object was made of lies, which a pointer to the object has as its
    /// address: absent where it was made of no place a pointer is made of.
    var placeAddress: PlaceAddress? { get }
    /// What stands for the object's vtable, one for each impl, which Rust compares a pointer to
    /// the object by after its address.
    var rustVtable: Swift.UInt { get }
}

extension DynamicLayout {
    public var madeLayout: RustLayout? { rustLayout() }

    public var placeAddress: PlaceAddress? { nil }

    public var rustVtable: Swift.UInt { Swift.UInt(bitPattern: ObjectIdentifier(type(of: self))) }
}

/// A trait object of the standard library's, which says where the value it was made of lies.
public protocol PlacedObject: DynamicLayout {
    var placeAddress: PlaceAddress? { get set }
}

extension PlacedObject {
    /// The same object, made of the value at `address`.
    public func placed(at address: PlaceAddress?) -> Self {
        var placed = self
        placed.placeAddress = address
        return placed
    }
}

extension RustLayout {
    /// The layout of `value`, of a type generic code is handed `layout` of: the value's own where
    /// the type is a trait object's, unsized and so of no size of its own, and the value is the
    /// object.
    public static func ofValue<Value>(_ value: Value, _ layout: RustLayout) -> RustLayout {
        if layout.size == 0, let object = value as? any DynamicLayout, let made = object.madeLayout {
            return made
        }
        return layout
    }
}

extension RustLayout {
    /// A `usize`'s, the target's pointer width, which the layouts of the standard library's own
    /// types the runtime makes objects of are made of.
    static let word = RustLayout(size: MemoryLayout<Swift.UInt>.size, align: MemoryLayout<Swift.UInt>.alignment)

    /// A `String`'s, and the standard library's error of text, which holds one: its capacity, its
    /// pointer and its length.
    public static let string = RustLayout(size: 3 * word.size, align: word.align)
}

extension RustLayout {
    /// A `str::Utf8Error`'s: where the valid text ends, and the length of what is not, if any.
    public static let utf8Error = RustLayout(size: 2 * word.size, align: word.align)

    /// A `&str`'s: its pointer and its length.
    public static let text = RustLayout(size: 2 * word.size, align: word.align)
}

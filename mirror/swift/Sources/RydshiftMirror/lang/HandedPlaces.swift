/// Where a part of a value of a generic type lies, by the layouts its code is handed.
extension RawPointers {
    /// The bytes the field `field` of the variant `variant` lies into a value of `Kind`.
    @inlinable public static func handedField<Kind: SortLayoutKind>(
        _ kind: Kind.Type, _ variant: Swift.UInt32, _ field: Swift.UInt32
    ) -> Swift.UInt {
        Swift.UInt(Kind.rust.fieldOffset(variant, field))
    }

    /// The bytes the element `index` of an array of elements of `Kind` lies into it.
    @inlinable public static func handedElement<Kind: SortLayoutKind>(
        _ kind: Kind.Type, _ index: Swift.UInt
    ) -> Swift.UInt {
        Swift.UInt(Kind.rust.size) * index
    }

    /// How a value of `Kind` lies.
    @inlinable public static func handedLayout<Kind: SortLayoutKind>(_ kind: Kind.Type) -> RustLayout {
        Kind.rust
    }

    /// The bytes a value of `Kind` spans.
    @inlinable public static func handedSize<Kind: SortLayoutKind>(_ kind: Kind.Type) -> Swift.Int {
        Kind.rust.size
    }
}

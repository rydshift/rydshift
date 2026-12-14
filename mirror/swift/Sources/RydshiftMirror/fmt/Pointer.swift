extension Formatter {
    /// `fmt::Pointer` of an address: its lowercase hex after `0x`, which `#` zero-pads to the
    /// width of a `usize` and its prefix unless a width is given.
    public func pointer(_ address: Swift.UInt) throws(Panic) -> FmtResult {
        let (wasAlternate, wasZeroPad, oldWidth) = (alternate, zeroPad, width)
        defer { (alternate, zeroPad, width) = (wasAlternate, wasZeroPad, oldWidth) }
        if alternate {
            zeroPad = true
            if width == nil { width = Swift.UInt.bitWidth / 4 + 2 }
        }
        alternate = true
        return try Integer<Swift.UInt>.LowerHex.fmt(address, self)
    }

    /// `fmt::Pointer` of a pointer to `length` elements or bytes: its address beside that.
    public func lengthPointer(_ address: Swift.UInt, _ length: Swift.UInt) throws(Panic) -> FmtResult {
        try widePointer(
            address, DynDebug { (field: Formatter) throws(Panic) in try Integer<Swift.UInt>.Debug.fmt(length, field) })
    }

    /// `fmt::Pointer` of a pointer to a trait object: its address beside its vtable's, as
    /// `DynMetadata` writes itself.
    public func objectPointer(_ address: Swift.UInt, _ vtable: Swift.UInt) throws(Panic) -> FmtResult {
        try widePointer(
            address,
            DynDebug { (field: Formatter) throws(Panic) in
                try Formatter.debugTuple(
                    field, Str("DynMetadata"),
                    [DynDebug { (held: Formatter) throws(Panic) in try held.pointer(vtable) }])
            })
    }

    private func widePointer(_ address: Swift.UInt, _ metadata: DynDebug) throws(Panic) -> FmtResult {
        try Formatter.debugStruct(
            self, Str("Pointer"),
            [
                (Str("addr"), DynDebug { (field: Formatter) throws(Panic) in try field.pointer(address) }),
                (Str("metadata"), metadata),
            ])
    }
}

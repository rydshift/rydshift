/// `Debug` of a slice's mutable runs, as Rust derives it: the pointer to what is left as `v`,
/// what exact runs leave over as `rem`, the size, and the marker of the elements' type, which
/// `RChunksExactMut` does not have.

extension MutSlice {
    /// Where its first element lies, each element laid out as `layout` says: in the vector, the
    /// deque or the box that holds them, or in the place of an array where a pointer to it gave
    /// that place an address.
    func address(_ layout: ElementRow) -> Swift.UInt {
        guard let lying = elementPlace(start, layout) else {
            fatalError("rydshift: the address of the elements of an array Swift holds by value, which no pointer to it gave an address")
        }
        return lying.address
    }
}

extension ChunksMut {
    /// The name of the type Rust's runs are.
    var name: Str {
        switch (anchor, exact) {
        case (.front, false): Str("ChunksMut")
        case (.front, true): Str("ChunksExactMut")
        case (.back, false): Str("RChunksMut")
        case (.back, true): Str("RChunksExactMut")
        }
    }

    /// The runs of elements written by `ElementDebug`, whose layout and name `Kind` gives.
    public enum Debug<ElementDebug: DebugWitness, Kind: TypeLayoutKind>: DebugWitness
    where ElementDebug.Value == Element {
        public typealias Value = ChunksMut<Element>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let layout = Kind.rust
            // What an `nth` past the end leaves is an empty slice at the elements' alignment.
            let address = value.emptied ? Swift.UInt(layout.align) : value.rest.address(ElementRow(layout))
            let length = value.emptied ? 0 : Swift.UInt(value.rest.count)
            var fields: [(Str, DynDebug)] = [
                (Str("v"), DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                    try inner.lengthPointer(address, length)
                })
            ]
            if value.exact {
                fields.append(
                    (Str("rem"), debugValue(value.leftOver.shared, Slices<Element>.Debug<ElementDebug>.self)))
            }
            fields.append(
                (Str("chunk_size"), debugValue(Swift.UInt(value.size), Integer<Swift.UInt>.Debug.self)))
            if !(value.exact && value.anchor == .back) {
                fields.append(
                    (Str("_marker"), DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                        for text in [Str("PhantomData<&mut "), Kind.name(), Str(">")] {
                            if case .err(let error) = try inner.writeStr(text) { return .err(error) }
                        }
                        return .ok(())
                    }))
            }
            return try Formatter.debugStruct(formatter, value.name, fields)
        }
    }
}

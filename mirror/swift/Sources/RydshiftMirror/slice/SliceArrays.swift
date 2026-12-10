/// A slice as arrays of a length the call names, and a slice of arrays as the elements they hold:
/// a shared slice's are copies, which nothing can change; a mutable slice's read and write the
/// elements where they are.
extension Slices {
    /// The elements of `slice`, whose count is a multiple of `length`, as arrays of `length`.
    static func arrays(_ slice: ArraySlice<Held>, _ length: Swift.Int) -> ArraySlice<[Held]> {
        ArraySlice(
            stride(from: slice.startIndex, to: slice.endIndex, by: length).map {value in 
                Swift.Array(slice[value..<(value + length)])
            })
    }

    /// `as_chunks`: the slice as arrays of `size` from its start, and what is left at its end.
    public static func asChunks(_ slice: ArraySlice<Held>, _ size: Swift.UInt, at location: Location) throws(Panic)
        -> (ArraySlice<[Held]>, ArraySlice<Held>)
    {
        guard size != 0 else { try Panics.raise("chunk size must be non-zero", at: location) }
        let length = Swift.Int(clamping: size)
        let split = slice.startIndex + slice.count / length * length
        return (arrays(slice[..<split], length), slice[split...])
    }

    /// `as_rchunks`: what is left at the slice's start, and the rest as arrays of `size`.
    public static func asRchunks(_ slice: ArraySlice<Held>, _ size: Swift.UInt, at location: Location) throws(Panic)
        -> (ArraySlice<Held>, ArraySlice<[Held]>)
    {
        guard size != 0 else { try Panics.raise("chunk size must be non-zero", at: location) }
        let length = Swift.Int(clamping: size)
        let split = slice.startIndex + slice.count % length
        return (slice[..<split], arrays(slice[split...], length))
    }

    /// `as_flattened`: the elements the arrays hold, in order.
    public static func asFlattened<Element>(_ slice: ArraySlice<Held>, _ size: Swift.UInt) -> ArraySlice<Element>
    where Held == [Element] {
        ArraySlice(slice.joined())
    }
}

extension MutSlice {
    /// The `&mut [T; N]` of the elements at `bounds`, positions of this slice: read as an array,
    /// and written back in their place.
    func arrayPlace(_ bounds: Swift.Range<Swift.Int>) -> MutRef<[Subject]> {
        let held = window(bounds)
        return MutRef(
            get: { Swift.Array(held.shared) },
            set: { (written: [Subject]) in held.lent.value = written[...] })
    }

    /// This slice, whose count is a multiple of `length`, as a slice of arrays of `length`, each
    /// read and written in its place.
    func arrays(_ length: Swift.Int) -> MutSlice<[Subject]> {
        MutSlice<[Subject]>(
            slice: MutRef(
                get: { Slices<Subject>.arrays(self.shared, length) },
                set: { (written: ArraySlice<[Subject]>) in self.lent.value = ArraySlice(written.joined()) }))
    }

    /// `first_chunk_mut`: the first `size` elements as an array, where there are as many.
    public func firstChunkMut(_ size: Swift.UInt) -> MutRef<[Subject]>? {
        let length = Swift.Int(clamping: size)
        return count >= length ? arrayPlace(0..<length) : nil
    }

    /// `last_chunk_mut`: the last `size` elements as an array, where there are as many.
    public func lastChunkMut(_ size: Swift.UInt) -> MutRef<[Subject]>? {
        let length = Swift.Int(clamping: size)
        return count >= length ? arrayPlace((count - length)..<count) : nil
    }

    /// `split_first_chunk_mut`: the first `size` elements as an array, and what follows them.
    public func splitFirstChunkMut(_ size: Swift.UInt) -> (MutRef<[Subject]>, MutSlice<Subject>)? {
        let length = Swift.Int(clamping: size)
        return count >= length ? (arrayPlace(0..<length), window(length..<count)) : nil
    }

    /// `split_last_chunk_mut`: what comes before the last `size` elements, and them as an array.
    public func splitLastChunkMut(_ size: Swift.UInt) -> (MutSlice<Subject>, MutRef<[Subject]>)? {
        let length = Swift.Int(clamping: size)
        let split = count - length
        return count >= length ? (window(0..<split), arrayPlace(split..<count)) : nil
    }

    /// `as_mut_array`: the slice as an array of `size` elements, where that is its length.
    public func asMutArray(_ size: Swift.UInt) -> MutRef<[Subject]>? {
        count == Swift.Int(clamping: size) ? arrayPlace(0..<count) : nil
    }

    /// `as_chunks_mut`: the slice as arrays of `size` from its start, and what is left at its end.
    public func asChunksMut(_ size: Swift.UInt, at location: Location) throws(Panic) -> (MutSlice<[Subject]>, MutSlice<Subject>) {
        guard size != 0 else { try Panics.raise("chunk size must be non-zero", at: location) }
        let length = Swift.Int(clamping: size)
        let split = count / length * length
        return (window(0..<split).arrays(length), window(split..<count))
    }

    /// `as_rchunks_mut`: what is left at the slice's start, and the rest as arrays of `size`.
    public func asRchunksMut(_ size: Swift.UInt, at location: Location) throws(Panic) -> (MutSlice<Subject>, MutSlice<[Subject]>) {
        guard size != 0 else { try Panics.raise("chunk size must be non-zero", at: location) }
        let length = Swift.Int(clamping: size)
        let split = count % length
        return (window(0..<split), window(split..<count).arrays(length))
    }

    /// `as_flattened_mut`: the elements the arrays of `size` hold, in order, each written in its
    /// array. Arrays of none hold nothing a write could reach.
    public func asFlattenedMut<Element>(_ size: Swift.UInt) -> MutSlice<Element> where Subject == [Element] {
        let length = Swift.Int(clamping: size)
        return MutSlice<Element>(
            slice: MutRef(
                get: { ArraySlice(self.shared.joined()) },
                set: { (written: ArraySlice<Element>) in
                    guard length > 0 else { return }
                    self.lent.value = Slices<Element>.arrays(written, length)
                }))
    }
}

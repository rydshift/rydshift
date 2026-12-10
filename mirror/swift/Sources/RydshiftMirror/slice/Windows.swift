/// `slice::Windows`: every run of `size` elements of a slice, each starting one after the last, as
/// Rust's steps them from either end. It knows how many are left, and is read by position wherever.
public final class Windows<Held>: Iter<ArraySlice<Held>> {
    var slice: ArraySlice<Held>
    let size: Swift.Int

    init(_ slice: ArraySlice<Held>, _ size: Swift.Int) {
        self.slice = slice
        self.size = size
    }

    /// The elements from the position `start` to `end` of what it has left.
    func part(_ start: Swift.Int, _ end: Swift.Int) -> ArraySlice<Held> {
        slice[(slice.startIndex + start)..<(slice.startIndex + end)]
    }

    var left: Swift.UInt {
        size > slice.count ? 0 : Swift.UInt(slice.count - size + 1)
    }

    override func nextImpl() throws(Panic) -> ArraySlice<Held>? {
        guard size <= slice.count else { return nil }
        let window = part(0, size)
        slice = slice.dropFirst()
        return window
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { (left, left) }
    override func lenImpl() throws(Panic) -> Swift.UInt { left }
    override func countImpl() throws(Panic) -> Swift.UInt { left }

    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> ArraySlice<Held>? {
        guard index <= Swift.UInt(slice.count), size <= slice.count - Swift.Int(index) else {
            slice = slice.prefix(0)
            return nil
        }
        let start = Swift.Int(index)
        let window = part(start, start + size)
        slice = slice.dropFirst(start + 1)
        return window
    }

    override func lastImpl() throws(Panic) -> ArraySlice<Held>? {
        guard size <= slice.count else { return nil }
        return part(slice.count - size, slice.count)
    }

    /// The last window, leaving what is left as it is where none is, as Rust's does; `nth_back`
    /// past the start empties it.
    override func nextBackImpl() throws(Panic) -> ArraySlice<Held>? {
        guard size <= slice.count else { return nil }
        let window = part(slice.count - size, slice.count)
        slice = slice.prefix(slice.count - 1)
        return window
    }

    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> ArraySlice<Held>? {
        guard index <= Swift.UInt(slice.count), size <= slice.count - Swift.Int(index) else {
            slice = slice.prefix(0)
            return nil
        }
        let end = slice.count - Swift.Int(index)
        let window = part(end - size, end)
        slice = slice.prefix(end - 1)
        return window
    }

    override var trustedLenImpl: Swift.Bool { true }
    override var accessImpl: Access { .coercible }
    override var sideEffectsImpl: Swift.Bool { false }

    override func itemImpl(at index: Swift.UInt) throws(Panic) -> ArraySlice<Held> {
        let start = Swift.Int(index)
        return part(start, start + size)
    }
}

extension Slices {
    /// `slice.windows(size)`, of a size that must not be zero.
    public static func windows(_ slice: ArraySlice<Held>, _ size: Swift.UInt, at location: Location) throws(Panic) -> Windows<Held> {
        guard size != 0 else { try Panics.raise("window size must be non-zero", at: location) }
        return Windows(slice, Swift.Int(clamping: size))
    }
}

extension Windows {
    /// `Windows` derives `Clone`: the runs it has left of the slice it borrows.
    public enum Clone: CloneWitness {
        public typealias Value = Windows<Held>

        public static func clone(_ value: Windows<Held>, at location: Location) throws(Panic) -> Windows<Held> {
            Windows(value.slice, value.size).dropsAs(value)
        }
    }
}

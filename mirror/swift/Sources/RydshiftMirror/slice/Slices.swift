/// The standard library's `[T]`, which a shared borrow holds as an `ArraySlice` of what it
/// borrows. Rust counts a slice's positions from zero, and Swift an `ArraySlice`'s from where it
/// begins in what it views.
public enum Slices<Held> {
    /// `slice[index]`, which Rust checks is in bounds.
    @inlinable
    public static func element(_ slice: ArraySlice<Held>, _ index: Swift.UInt, at location: Location) throws(Panic) -> Held {
        guard index < Swift.UInt(slice.count) else {
            try Panics.raise("index out of bounds: the len is \(slice.count) but the index is \(index)", at: location)
        }
        return slice[slice.startIndex + Swift.Int(index)]
    }

    /// `slice::from_ref`: the one value a shared borrow reaches, as a slice of it.
    public static func fromRef(_ value: Held) -> ArraySlice<Held> {
        [value]
    }

    /// `slice.get(index)`.
    @inlinable
    public static func get(_ slice: ArraySlice<Held>, _ index: Swift.UInt) -> Held? {
        index < Swift.UInt(slice.count) ? slice[slice.startIndex + Swift.Int(index)] : nil
    }

    /// `&slice[start..end]`.
    public static func range(_ slice: ArraySlice<Held>, _ start: Swift.UInt, _ end: Swift.UInt, at location: Location)
        throws(Panic) -> ArraySlice<Held>
    {
        part(slice, try SliceRange.range(start, end, slice.count, at: location))
    }

    /// `&slice[start..]`.
    public static func from(_ slice: ArraySlice<Held>, _ start: Swift.UInt, at location: Location) throws(Panic) -> ArraySlice<Held> {
        part(slice, try SliceRange.from(start, slice.count, at: location))
    }

    /// `&slice[..end]`.
    public static func to(_ slice: ArraySlice<Held>, _ end: Swift.UInt, at location: Location) throws(Panic) -> ArraySlice<Held> {
        try range(slice, 0, end, at: location)
    }

    /// `&slice[start..=end]`.
    public static func through(_ slice: ArraySlice<Held>, _ start: Swift.UInt, _ end: Swift.UInt, at location: Location)
        throws(Panic) -> ArraySlice<Held>
    {
        part(slice, try SliceRange.inclusive(start, end, false, slice.count, at: location))
    }

    /// `&slice[range]`, of a range held as a value.
    public static func within(_ slice: ArraySlice<Held>, _ range: RustRange<Swift.UInt>, at location: Location) throws(Panic)
        -> ArraySlice<Held>
    {
        try Slices.range(slice, range.start, range.end, at: location)
    }

    /// `&slice[range]`, of an inclusive range held as a value, which names nothing once spent.
    public static func inclusive(_ slice: ArraySlice<Held>, _ range: RustRangeInclusive<Swift.UInt>, at location: Location)
        throws(Panic) -> ArraySlice<Held>
    {
        part(slice, try SliceRange.inclusive(range.start, range.end, range.exhausted, slice.count, at: location))
    }

    /// `&slice[(start, end)]`, of a pair of `Bound`s.
    public static func bounded(_ slice: ArraySlice<Held>, _ start: Bound<Swift.UInt>, _ end: Bound<Swift.UInt>, at location: Location)
        throws(Panic) -> ArraySlice<Held>
    {
        part(slice, try SliceRange.bounded(start, end, slice.count, at: location))
    }

    /// What the rest of a slice pattern borrows: the elements past the first `prefix` and before
    /// the last `suffix`, which the pattern has checked there are.
    public static func rest(_ slice: ArraySlice<Held>, _ prefix: Swift.Int, _ suffix: Swift.Int) -> ArraySlice<Held> {
        part(slice, prefix..<(slice.count - suffix))
    }

    /// The rest of a slice pattern of a mutable slice, borrowed to read.
    public static func rest(_ slice: MutSlice<Held>, _ prefix: Swift.Int, _ suffix: Swift.Int) -> ArraySlice<Held> {
        rest(slice.shared, prefix, suffix)
    }

    /// The elements at `bounds`, positions counted from where `slice` begins.
    static func part(_ slice: ArraySlice<Held>, _ bounds: Swift.Range<Swift.Int>) -> ArraySlice<Held> {
        slice[(slice.startIndex + bounds.lowerBound)..<(slice.startIndex + bounds.upperBound)]
    }

    /// `slice.contains(needle)`: whether an element is equal to it, each compared as the
    /// element's `==` compares.
    public static func contains<Compared: PartialEqWitness>(
        _ slice: ArraySlice<Held>, _ needle: Held, _ witness: Compared.Type
    ) throws(Panic) -> Swift.Bool where Compared.Value == Held, Compared.Other == Held {
        for element in slice where try Compared.eq(
            element, needle, at: StdLocations.current.slices.sliceContainsCompare)
        {
            return true
        }
        return false
    }

    /// `Default` of `&[T]`: the empty slice.
    public enum Default: DefaultWitness {
        public typealias Value = ArraySlice<Held>

        public static func `default`() throws(Panic) -> ArraySlice<Held> { [] }
    }

    /// A list of its elements' `Debug`.
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Held {
        public typealias Value = ArraySlice<Held>

        public static func fmt(_ value: ArraySlice<Held>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugList.entries(formatter, Array(value), Element.self)
        }
    }

    public enum PartialEq<Element: PartialEqWitness>: PartialEqWitness where Element.Value == Held {
        public typealias Value = ArraySlice<Held>
        public typealias Other = ArraySlice<Element.Other>

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try equal(value, other, Element.self)
        }
    }

    /// A slice against an array.
    public enum PartialEqArray<Element: PartialEqWitness>: PartialEqWitness where Element.Value == Held {
        public typealias Value = ArraySlice<Held>
        public typealias Other = [Element.Other]

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try equal(value, other, Element.self)
        }
    }

    /// A slice against a vector.
    public enum PartialEqVec<Element: PartialEqWitness>: PartialEqWitness where Element.Value == Held {
        public typealias Value = ArraySlice<Held>
        public typealias Other = Vec<Element.Other>

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try equal(value, other.elements, Element.self)
        }
    }
}

/// Rust's equality of slices: as long, and no element unequal to the other's at its position, by
/// each element's `ne`.
func equal<Compared: Collection, Against: Collection, Element: PartialEqWitness>(
    _ value: Compared, _ other: Against, _ witness: Element.Type
) throws(Panic) -> Swift.Bool where Compared.Element == Element.Value, Against.Element == Element.Other {
    guard value.count == other.count else { return false }
    for (element, compared) in zip(value, other) where try Element.ne(element, compared) {
        return false
    }
    return true
}

extension Slices {
    /// `<[u8]>::eq_ignore_ascii_case`: as long as `other`, and equal to it byte by byte as each
    /// byte's ASCII lowercase.
    public static func eqIgnoreAsciiCase(_ bytes: ArraySlice<Held>, _ other: ArraySlice<Held>) -> Swift.Bool
    where Held == UInt8 {
        bytes.count == other.count && zip(bytes, other).allSatisfy { (pair: (UInt8, UInt8)) in
            lowerAscii(pair.0) == lowerAscii(pair.1)
        }
    }

    static func lowerAscii(_ byte: UInt8) -> UInt8 where Held == UInt8 {
        byte >= 0x41 && byte <= 0x5a ? byte | 0x20 : byte
    }
}

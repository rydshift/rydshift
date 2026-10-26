/// The standard library's `[T]`, which a shared borrow holds as an `ArraySlice` of what it
/// borrows. Rust counts a slice's positions from zero, and Swift an `ArraySlice`'s from where it
/// begins in what it views.
public enum Slices<T> {
    /// `slice[index]`, which Rust checks is in bounds.
    @inlinable
    public static func element(_ slice: ArraySlice<T>, _ index: Swift.UInt) throws(Panic) -> T {
        guard index < Swift.UInt(slice.count) else {
            try Panics.raise("index out of bounds: the len is \(slice.count) but the index is \(index)")
        }
        return slice[slice.startIndex + Swift.Int(index)]
    }

    /// `slice.get(index)`.
    @inlinable
    public static func get(_ slice: ArraySlice<T>, _ index: Swift.UInt) -> T? {
        index < Swift.UInt(slice.count) ? slice[slice.startIndex + Swift.Int(index)] : nil
    }

    /// `&slice[start..end]`.
    public static func range(_ slice: ArraySlice<T>, _ start: Swift.UInt, _ end: Swift.UInt)
        throws(Panic) -> ArraySlice<T>
    {
        let length = Swift.UInt(slice.count)
        guard start <= end, end <= length else { try failed(start, end, length) }
        return part(slice, start, end)
    }

    /// `&slice[start..]`.
    public static func from(_ slice: ArraySlice<T>, _ start: Swift.UInt) throws(Panic) -> ArraySlice<T> {
        let length = Swift.UInt(slice.count)
        guard start <= length else { try failed(start, length, length) }
        return part(slice, start, length)
    }

    /// `&slice[..end]`.
    public static func to(_ slice: ArraySlice<T>, _ end: Swift.UInt) throws(Panic) -> ArraySlice<T> {
        try range(slice, 0, end)
    }

    /// `&slice[start..=end]`: the end is past the last position only below the length.
    public static func through(_ slice: ArraySlice<T>, _ start: Swift.UInt, _ end: Swift.UInt)
        throws(Panic) -> ArraySlice<T>
    {
        let length = Swift.UInt(slice.count)
        if end < length && start <= end + 1 { return part(slice, start, end + 1) }
        try failed(start, end, length)
    }

    static func part(_ slice: ArraySlice<T>, _ start: Swift.UInt, _ end: Swift.UInt) -> ArraySlice<T> {
        slice[(slice.startIndex + Swift.Int(start))..<(slice.startIndex + Swift.Int(end))]
    }

    /// `slice_index_fail`: why `start..end` does not index a slice of `length`.
    static func failed(_ start: Swift.UInt, _ end: Swift.UInt, _ length: Swift.UInt) throws(Panic) -> Never {
        if start > length {
            try Panics.raise("range start index \(start) out of range for slice of length \(length)")
        }
        if end > length {
            try Panics.raise("range end index \(end) out of range for slice of length \(length)")
        }
        if start > end {
            try Panics.raise("slice index starts at \(start) but ends at \(end)")
        }
        try Panics.raise("range end index \(end) out of range for slice of length \(length)")
    }

    /// `slice.contains(needle)`: whether an element is equal to it, each compared as the
    /// element's `==` compares.
    public static func contains<Compared: PartialEqWitness>(
        _ slice: ArraySlice<T>, _ needle: T, _ witness: Compared.Type
    ) throws(Panic) -> Swift.Bool where Compared.Value == T, Compared.Other == T {
        for element in slice where try Compared.eq(element, needle) { return true }
        return false
    }

    /// `slice.to_vec()`: a vector of each element's clone.
    public static func toVec<Cloned: CloneWitness>(_ slice: ArraySlice<T>, _ witness: Cloned.Type)
        throws(Panic) -> Vec<T> where Cloned.Value == T
    {
        var elements: [T] = []
        elements.reserveCapacity(slice.count)
        for element in slice { elements.append(try Cloned.clone(element)) }
        return Vec(elements: elements)
    }

    /// A list of its elements' `Debug`.
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == T {
        public typealias Value = ArraySlice<T>

        public static func fmt(_ value: ArraySlice<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugList.entries(formatter, Array(value), Element.self)
        }
    }

    public enum PartialEq<Element: PartialEqWitness>: PartialEqWitness where Element.Value == T {
        public typealias Value = ArraySlice<T>
        public typealias Other = ArraySlice<Element.Other>

        public static func eq(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
            try equal(value, other, Element.self)
        }
    }

    /// A slice against an array.
    public enum PartialEqArray<Element: PartialEqWitness>: PartialEqWitness where Element.Value == T {
        public typealias Value = ArraySlice<T>
        public typealias Other = [Element.Other]

        public static func eq(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
            try equal(value, other, Element.self)
        }
    }

    /// A slice against a vector.
    public enum PartialEqVec<Element: PartialEqWitness>: PartialEqWitness where Element.Value == T {
        public typealias Value = ArraySlice<T>
        public typealias Other = Vec<Element.Other>

        public static func eq(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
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

/// `SliceIndex<T>` of an index: what generic code bound by it reaches a slice or text through, as
/// Rust's impls reach it: a position, or a range of positions, borrowed, lent, or none where an
/// index by it panics, which `index` and `index_mut` do as Rust's do.
public protocol SliceIndexWitness {
    associatedtype Value
    /// What it indexes borrowed, and lent.
    associatedtype Container
    associatedtype Lending
    /// What it reaches borrowed, and lent.
    associatedtype Output
    associatedtype Lent
    static func get(_ index: Value, _ container: Container) -> Output?
    static func getMut(_ index: Value, _ container: Lending) -> Lent?
    static func index(_ index: Value, _ container: Container, at location: Location) throws(Panic) -> Output
    static func indexMut(_ index: Value, _ container: Lending, at location: Location) throws(Panic) -> Lent
    /// `index` of `container`, which `lying` is where it lies, as the place of what it reaches.
    static func indexLent(_ index: Value, _ container: Container, _ lying: Lending, at location: Location) throws(Panic)
        -> MutRef<Output>
}

extension SliceIndexWitness {
    public static func indexLent(_ index: Value, _ container: Container, _ lying: Lending, at location: Location)
        throws(Panic) -> MutRef<Output>
    {
        RawPointers.fixed(try self.index(index, container, at: location))
    }
}

/// A range of positions a slice or text is indexed by: the positions it names of what holds
/// `length`, none where an index by it panics, or that panic, as Rust's impl for it raises it.
public protocol PositionRange {
    func tried(_ length: Swift.Int) -> Swift.Range<Swift.Int>?
    func indexed(_ length: Swift.Int, at location: Location) throws(Panic) -> Swift.Range<Swift.Int>
    /// The text it names, between char boundaries, none, or `slice_error_fail`'s panic.
    func triedText(_ text: Str) -> Str?
    func text(_ text: Str, at location: Location) throws(Panic) -> Str
}

extension RustRange: PositionRange where Subject == Swift.UInt {
    public func tried(_ length: Swift.Int) -> Swift.Range<Swift.Int>? {
        start <= end && end <= Swift.UInt(length) ? Swift.Int(start)..<Swift.Int(end) : nil
    }

    public func indexed(_ length: Swift.Int, at location: Location) throws(Panic) -> Swift.Range<Swift.Int> {
        try SliceRange.range(start, end, length, at: location)
    }

    public func triedText(_ text: Str) -> Str? { text.getRange(start, end) }

    public func text(_ text: Str, at location: Location) throws(Panic) -> Str { try text.range(start, end, at: location) }
}

extension RustRangeFrom: PositionRange where Subject == Swift.UInt {
    public func tried(_ length: Swift.Int) -> Swift.Range<Swift.Int>? {
        start <= Swift.UInt(length) ? Swift.Int(start)..<length : nil
    }

    public func indexed(_ length: Swift.Int, at location: Location) throws(Panic) -> Swift.Range<Swift.Int> {
        try SliceRange.from(start, length, at: location)
    }

    public func triedText(_ text: Str) -> Str? { text.getFrom(start) }

    public func text(_ text: Str, at location: Location) throws(Panic) -> Str { try text.from(start, at: location) }
}

extension RustRangeTo: PositionRange where Element == Swift.UInt {
    public func tried(_ length: Swift.Int) -> Swift.Range<Swift.Int>? {
        end <= Swift.UInt(length) ? 0..<Swift.Int(end) : nil
    }

    public func indexed(_ length: Swift.Int, at location: Location) throws(Panic) -> Swift.Range<Swift.Int> {
        try SliceRange.range(0, end, length, at: location)
    }

    public func triedText(_ text: Str) -> Str? { text.getTo(end) }

    public func text(_ text: Str, at location: Location) throws(Panic) -> Str { try text.to(end, at: location) }
}

/// `str_index_overflow_fail`: an inclusive range of text that ends at `usize::MAX`.
func textOverflow(at location: Location) throws(Panic) -> Never {
    try Panics.raise("attempted to index str up to maximum usize", at: location)
}

extension RustRangeInclusive: PositionRange where Subject == Swift.UInt {
    public func tried(_ length: Swift.Int) -> Swift.Range<Swift.Int>? {
        guard end < Swift.UInt(length) else { return nil }
        let first = exhausted ? end + 1 : start
        return first <= end + 1 ? Swift.Int(first)..<Swift.Int(end + 1) : nil
    }

    public func indexed(_ length: Swift.Int, at location: Location) throws(Panic) -> Swift.Range<Swift.Int> {
        try SliceRange.inclusive(start, end, exhausted, length, at: location)
    }

    public func triedText(_ text: Str) -> Str? {
        end == .max ? nil : text.getRange(exhausted ? end + 1 : start, end + 1)
    }

    public func text(_ text: Str, at location: Location) throws(Panic) -> Str {
        if end == .max { try textOverflow(at: location) }
        return try text.range(exhausted ? end + 1 : start, end + 1, at: location)
    }
}

extension RustRangeToInclusive: PositionRange where Element == Swift.UInt {
    public func tried(_ length: Swift.Int) -> Swift.Range<Swift.Int>? {
        end < Swift.UInt(length) ? 0..<Swift.Int(end + 1) : nil
    }

    public func indexed(_ length: Swift.Int, at location: Location) throws(Panic) -> Swift.Range<Swift.Int> {
        try SliceRange.inclusive(0, end, false, length, at: location)
    }

    public func triedText(_ text: Str) -> Str? { end == .max ? nil : text.getRange(0, end + 1) }

    public func text(_ text: Str, at location: Location) throws(Panic) -> Str {
        if end == .max { try textOverflow(at: location) }
        return try text.range(0, end + 1, at: location)
    }
}

extension RustRangeFull: PositionRange {
    public func tried(_ length: Swift.Int) -> Swift.Range<Swift.Int>? { 0..<length }
    public func indexed(_ length: Swift.Int, at location: Location) throws(Panic) -> Swift.Range<Swift.Int> { 0..<length }
    public func triedText(_ text: Str) -> Str? { text }
    public func text(_ text: Str, at location: Location) throws(Panic) -> Str { text }
}

extension Slices {
    /// `SliceIndex<[T]>` of a position, whose element is lent by its place.
    public enum ByPosition: SliceIndexWitness {
        public static func get(_ index: Swift.UInt, _ container: ArraySlice<Held>) -> Held? { Slices.get(container, index) }

        public static func getMut(_ index: Swift.UInt, _ container: MutSlice<Held>) -> MutRef<Held>? { container.getMut(index) }

        public static func index(_ index: Swift.UInt, _ container: ArraySlice<Held>, at location: Location) throws(Panic) -> Held {
            try Slices.element(container, index, at: location)
        }

        public static func indexMut(_ index: Swift.UInt, _ container: MutSlice<Held>, at location: Location) throws(Panic)
            -> MutRef<Held>
        {
            _ = try Slices.element(container.shared, index, at: location)
            return container.place(Swift.Int(index))
        }

        public static func indexLent(
            _ index: Swift.UInt, _ container: ArraySlice<Held>, _ lying: MutSlice<Held>, at location: Location
        ) throws(Panic) -> MutRef<Held> {
            try indexMut(index, lying, at: location)
        }
    }

    /// `SliceIndex<[T]>` of a position, whose element is an object lent as itself.
    public enum ByPositionObject: SliceIndexWitness {
        public static func get(_ index: Swift.UInt, _ container: ArraySlice<Held>) -> Held? { Slices.get(container, index) }

        public static func getMut(_ index: Swift.UInt, _ container: MutSlice<Held>) -> Held? { Slices.get(container.shared, index) }

        public static func index(_ index: Swift.UInt, _ container: ArraySlice<Held>, at location: Location) throws(Panic) -> Held {
            try Slices.element(container, index, at: location)
        }

        public static func indexMut(_ index: Swift.UInt, _ container: MutSlice<Held>, at location: Location) throws(Panic) -> Held {
            try Slices.element(container.shared, index, at: location)
        }
    }

    /// `SliceIndex<[T]>` of a range of positions.
    public enum ByRange<Range: PositionRange>: SliceIndexWitness {
        public static func get(_ index: Range, _ container: ArraySlice<Held>) -> ArraySlice<Held>? {
            index.tried(container.count).map { value in Slices.part(container, value) }
        }

        public static func getMut(_ index: Range, _ container: MutSlice<Held>) -> MutSlice<Held>? {
            index.tried(container.count).map { value in container.window(value) }
        }

        public static func index(_ index: Range, _ container: ArraySlice<Held>, at location: Location) throws(Panic)
            -> ArraySlice<Held>
        {
            Slices.part(container, try index.indexed(container.count, at: location))
        }

        public static func indexMut(_ index: Range, _ container: MutSlice<Held>, at location: Location) throws(Panic)
            -> MutSlice<Held>
        {
            container.window(try index.indexed(container.count, at: location))
        }

        public static func indexLent(
            _ index: Range, _ container: ArraySlice<Held>, _ lying: MutSlice<Held>, at location: Location
        ) throws(Panic) -> MutRef<ArraySlice<Held>> {
            try indexMut(index, lying, at: location).lent
        }
    }

    /// `SliceIndex<[T]>` of a pair of `Bound`s.
    public enum ByBounds: SliceIndexWitness {
        public typealias Value = (Bound<Swift.UInt>, Bound<Swift.UInt>)

        public static func get(_ index: Value, _ container: ArraySlice<Held>) -> ArraySlice<Held>? {
            SliceRange.tryBounded(index.0, index.1, container.count).map { value in Slices.part(container, value) }
        }

        public static func getMut(_ index: Value, _ container: MutSlice<Held>) -> MutSlice<Held>? {
            SliceRange.tryBounded(index.0, index.1, container.count).map { value in container.window(value) }
        }

        public static func index(_ index: Value, _ container: ArraySlice<Held>, at location: Location) throws(Panic)
            -> ArraySlice<Held>
        {
            Slices.part(container, try SliceRange.bounded(index.0, index.1, container.count, at: location))
        }

        public static func indexMut(_ index: Value, _ container: MutSlice<Held>, at location: Location) throws(Panic)
            -> MutSlice<Held>
        {
            try container.bounded(index.0, index.1, at: location)
        }

        public static func indexLent(
            _ index: Value, _ container: ArraySlice<Held>, _ lying: MutSlice<Held>, at location: Location
        ) throws(Panic) -> MutRef<ArraySlice<Held>> {
            try indexMut(index, lying, at: location).lent
        }
    }
}

extension Str {
    /// The text `range` names of the text a `&mut str` lends, lent so writes reach it.
    static func lent(_ text: MutRef<Str>, _ part: Str) -> MutRef<Str> {
        let offset = part.bytes.startIndex - text.value.bytes.startIndex
        let count = part.bytes.count
        return MutRef(
            get: { Str(bytes: text.value.bytes[(text.value.bytes.startIndex + offset)...].prefix(count)) },
            set: { (written: Str) in
                var bytes = Array(text.value.bytes)
                bytes.replaceSubrange(offset..<(offset + count), with: written.bytes)
                text.value = Str(bytes: bytes[...])
            })
    }

    /// `SliceIndex<str>` of a range of positions.
    public enum ByRange<Range: PositionRange>: SliceIndexWitness {
        public static func get(_ index: Range, _ container: Str) -> Str? { index.triedText(container) }

        public static func getMut(_ index: Range, _ container: MutRef<Str>) -> MutRef<Str>? {
            index.triedText(container.value).map { value in Str.lent(container, value) }
        }

        public static func index(_ index: Range, _ container: Str, at location: Location) throws(Panic) -> Str {
            try index.text(container, at: location)
        }

        public static func indexMut(_ index: Range, _ container: MutRef<Str>, at location: Location) throws(Panic)
            -> MutRef<Str>
        {
            Str.lent(container, try index.text(container.value, at: location))
        }
    }
}

extension Str {
    /// `into_slice_range` of a pair of `Bound`s over text of `length` bytes: none where an end
    /// overflows, which `index` panics at.
    static func bounded(_ start: Bound<Swift.UInt>, _ end: Bound<Swift.UInt>, _ length: Swift.UInt)
        -> (Swift.UInt, Swift.UInt)?
    {
        let first: Swift.UInt
        switch start {
        case .Included(let bound): first = bound
        case .Excluded(let bound):
            guard bound < .max else { return nil }
            first = bound + 1
        case .Unbounded: first = 0
        }
        let after: Swift.UInt
        switch end {
        case .Included(let bound):
            guard bound < .max else { return nil }
            after = bound + 1
        case .Excluded(let bound): after = bound
        case .Unbounded: after = length
        }
        return (first, after)
    }

    /// `SliceIndex<str>` of a pair of `Bound`s.
    public enum ByBounds: SliceIndexWitness {
        public typealias Value = (Bound<Swift.UInt>, Bound<Swift.UInt>)

        static func range(_ index: Value, _ text: Str, at location: Location) throws(Panic) -> Str {
            if case .Excluded(.max) = index.0 {
                try Panics.raise("attempted to index slice from after maximum usize", at: location)
            }
            if case .Included(.max) = index.1 {
                try Panics.raise("attempted to index slice up to maximum usize", at: location)
            }
            guard let (first, after) = Str.bounded(index.0, index.1, text.length) else {
                try Panics.raise("attempted to index slice up to maximum usize", at: location)
            }
            return try text.range(first, after, at: location)
        }

        public static func get(_ index: Value, _ container: Str) -> Str? {
            Str.bounded(index.0, index.1, container.length).flatMap { value in container.getRange(value.0, value.1) }
        }

        public static func getMut(_ index: Value, _ container: MutRef<Str>) -> MutRef<Str>? {
            get(index, container.value).map { value in Str.lent(container, value) }
        }

        public static func index(_ index: Value, _ container: Str, at location: Location) throws(Panic) -> Str {
            try range(index, container, at: location)
        }

        public static func indexMut(_ index: Value, _ container: MutRef<Str>, at location: Location) throws(Panic)
            -> MutRef<Str>
        {
            Str.lent(container, try range(index, container.value, at: location))
        }
    }

    /// `Index<I> for str`, `I: SliceIndex<str>`: what `I` reaches.
    public enum IndexBy<Indexing: SliceIndexWitness>: IndexWitness where Indexing.Container == Str {
        public static func index(_ value: Str, _ index: Indexing.Value, at location: Location) throws(Panic)
            -> Indexing.Output
        {
            try Indexing.index(index, value, at: location)
        }
    }

    public enum IndexMutBy<Indexing: SliceIndexWitness>: IndexMutWitness
    where Indexing.Container == Str, Indexing.Lending == MutRef<Str> {
        public typealias Bound0 = IndexBy<Indexing>

        public static func indexMut(_ value: MutRef<Str>, _ index: Indexing.Value, at location: Location) throws(Panic)
            -> Indexing.Lent
        {
            try Indexing.indexMut(index, value, at: location)
        }
    }
}

extension RustString {
    /// `Index<I> for String`, `I: SliceIndex<str>`: what `I` reaches of its text.
    public enum IndexBy<Indexing: SliceIndexWitness>: IndexWitness where Indexing.Container == Str {
        public static func index(_ value: RustString, _ index: Indexing.Value, at location: Location) throws(Panic)
            -> Indexing.Output
        {
            try Indexing.index(index, value.str, at: location)
        }
    }

    public enum IndexMutBy<Indexing: SliceIndexWitness>: IndexMutWitness
    where Indexing.Container == Str, Indexing.Lending == MutRef<Str> {
        public typealias Bound0 = IndexBy<Indexing>

        public static func indexMut(_ value: MutRef<RustString>, _ index: Indexing.Value, at location: Location)
            throws(Panic) -> Indexing.Lent
        {
            try Indexing.indexMut(index, value.value.lentStr(), at: location)
        }
    }
}

extension Slices {
    /// `Index<I> for [T]`, `I: SliceIndex<[T]>`: what `I` reaches.
    public enum IndexBy<Indexing: SliceIndexWitness>: IndexWitness where Indexing.Container == ArraySlice<Held> {
        public static func index(_ value: ArraySlice<Held>, _ index: Indexing.Value, at location: Location) throws(Panic)
            -> Indexing.Output
        {
            try Indexing.index(index, value, at: location)
        }
    }

    public enum IndexMutBy<Indexing: SliceIndexWitness>: IndexMutWitness
    where Indexing.Container == ArraySlice<Held>, Indexing.Lending == MutSlice<Held> {
        public typealias Bound0 = IndexBy<Indexing>

        public static func indexMut(_ value: MutRef<ArraySlice<Held>>, _ index: Indexing.Value, at location: Location)
            throws(Panic) -> Indexing.Lent
        {
            try Indexing.indexMut(index, MutSlice(slice: value), at: location)
        }
    }
}

extension Vec {
    /// `Index<I> for Vec<T>`, `I: SliceIndex<[T]>`: what `I` reaches of its elements.
    public enum IndexBy<Indexing: SliceIndexWitness>: IndexWitness where Indexing.Container == ArraySlice<Held> {
        public static func index(_ value: Vec<Held>, _ index: Indexing.Value, at location: Location) throws(Panic)
            -> Indexing.Output
        {
            try Indexing.index(index, value.elements[...], at: location)
        }
    }

    public enum IndexMutBy<Indexing: SliceIndexWitness>: IndexMutWitness
    where Indexing.Container == ArraySlice<Held>, Indexing.Lending == MutSlice<Held> {
        public typealias Bound0 = IndexBy<Indexing>

        public static func indexMut(_ value: MutRef<Vec<Held>>, _ index: Indexing.Value, at location: Location)
            throws(Panic) -> Indexing.Lent
        {
            try Indexing.indexMut(index, MutSlice(vector: value.value), at: location)
        }
    }
}

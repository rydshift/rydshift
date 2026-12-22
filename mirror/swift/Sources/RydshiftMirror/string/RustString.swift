/// `String`: UTF-8 text the string alone holds. A move of a string shares the object, which
/// Rust never reaches again through the place it moved from, so a `&mut` of a string is the
/// string itself.
public final class RustString {
    public var bytes: [UInt8]
    /// `RawVec<u8>`'s cap, unknown only where no Rust buffer handed it to the runtime.
    var cap: Cap

    init(bytes: [UInt8], cap: Cap) {
        self.bytes = bytes
        self.cap = cap
    }

    /// Text made where nothing models how Rust allocated its buffer.
    public convenience init(bytes: [UInt8]) {
        self.init(bytes: bytes, cap: nil)
    }

    /// `String::new`.
    public convenience init() {
        self.init(bytes: [], cap: 0)
    }

    /// `mem::replace` of the string a `&mut` is, and an assignment through one: it holds
    /// `other`'s text, and what it held is a string of its own.
    public func replace(with other: RustString) -> RustString {
        let old = RustString(bytes: bytes, cap: cap)
        bytes = other.bytes
        cap = other.cap
        return old
    }

    /// `mem::swap` of two strings.
    public func swap(with other: RustString) {
        if self === other { return }
        Swift.swap(&bytes, &other.bytes)
        Swift.swap(&cap, &other.cap)
    }

    /// `String::from` of a `&str`, and `to_string` and `to_owned` of one.
    public convenience init(_ text: Str) {
        self.init(bytes: Array(text.bytes), cap: Swift.UInt(text.bytes.count))
    }

    /// `String::from` of a `char`: its UTF-8.
    public convenience init(char character: Unicode.Scalar) {
        let encoded = Char.utf8(character)
        self.init(bytes: encoded, cap: Swift.UInt(encoded.count))
    }

    /// `as_str`, and `Deref`: the text, borrowed.
    public var str: Str {
        Str(bytes: bytes[...])
    }

    /// `as_mut_str`: a `&mut` of its text, whose writes are the string's.
    public func lentStr() -> MutRef<Str> {
        MutRef(get: { self.str }, set: { (written: Str) in self.overwrite(with: written.bytes) })
    }

    /// Writes `written` where its bytes are, in the buffer it has: a `&mut str` changes none of
    /// how many there are.
    private func overwrite(with written: ArraySlice<UInt8>) {
        guard written.count == bytes.count else {
            bytes = Array(written)
            return
        }
        bytes.replaceSubrange(bytes.startIndex..<bytes.endIndex, with: written)
    }

    /// `len`: how many bytes.
    public var len: Swift.UInt {
        Swift.UInt(bytes.count)
    }

    public var isEmpty: Swift.Bool {
        bytes.isEmpty
    }

    public func push(_ character: Unicode.Scalar) throws(Panic) {
        let encoded = Char.utf8(character)
        try reserve(Swift.UInt(encoded.count))
        bytes.append(contentsOf: encoded)
    }

    public func pushStr(_ text: Str) throws(Panic) {
        try reserve(Swift.UInt(text.bytes.count))
        bytes.append(contentsOf: text.bytes)
    }

    /// `truncate`: the first `length` bytes, where that is no longer than the text and ends
    /// where a `char` starts.
    public func truncate(_ length: Swift.UInt, at location: Location) throws(Panic) {
        guard length <= len else { return }
        guard str.isCharBoundary(length) else {
            try Panics.raise("assertion failed: self.is_char_boundary(new_len)", at: location)
        }
        bytes.removeLast(bytes.count - Swift.Int(length))
    }

    /// `pop`: the last `char`, taken off the text.
    public func pop() -> Unicode.Scalar? {
        guard let last = str.characters.last else { return nil }
        bytes.removeLast(Char.utf8(last).count)
        return last
    }

    /// `insert`: `character` at the byte `index`, which must start a `char` or be the end.
    public func insert(
        _ index: Swift.UInt, _ character: Unicode.Scalar, at location: Location
    ) throws(Panic) {
        try insertStr(index, Str(bytes: ArraySlice(Char.utf8(character))), at: location)
    }

    /// `insert_str`: `text` at the byte `index`, which must start a `char` or be the end.
    public func insertStr(_ index: Swift.UInt, _ text: Str, at location: Location) throws(Panic) {
        guard str.isCharBoundary(index) else {
            try Panics.raise("assertion failed: self.is_char_boundary(idx)", at: location)
        }
        try reserve(Swift.UInt(text.bytes.count))
        bytes.insert(contentsOf: text.bytes, at: Swift.Int(index))
    }

    public func clear() {
        bytes.removeAll(keepingCapacity: true)
    }

    /// `String::retain`: each character handed to `keep` in order, those it rejects taken out.
    /// Nothing is written before the first it rejects, so a panic there leaves the text whole;
    /// after it, Rust's guard cuts the text to what was kept so far, the rest dropped.
    public func retain(_ keep: (Unicode.Scalar) throws(Panic) -> Swift.Bool) throws(Panic) {
        let length = bytes.count
        var read = 0
        var write = 0
        while true {
            guard read < length else { return }
            let width = Chars.width(bytes[read])
            let kept = try keep(Chars.scalar(bytes, read, width))
            read += width
            if !kept {
                write = read - width
                break
            }
        }
        defer { bytes.removeSubrange(write..<length) }
        while read < length {
            let width = Chars.width(bytes[read])
            if try keep(Chars.scalar(bytes, read, width)) {
                for offset in 0..<width { bytes[write + offset] = bytes[read + offset] }
                write += width
            }
            read += width
        }
    }

    /// `format!`: the text `arguments` write, which panics where an implementation fails on
    /// its own.
    public static func format(_ arguments: Arguments) throws(Panic) -> RustString {
        if let text = arguments.asStr() { return RustString(text) }
        let output = try withCapacity(arguments.estimatedCapacity)
        if case .err = try arguments.write(to: output) {
            try Panics.raise("\(streamDidNot): Error", at: StdLocations.current.text.stringFormat)
        }
        return output
    }

    /// `to_string` of a value by its `Display`, as the standard library specializes it at the
    /// value's type, which panics where the implementation fails.
    public static func displayed<Shown: DisplayWitness>(_ value: Shown.Value, _ shown: Shown.Type)
        throws(Panic) -> RustString
    {
        try Shown._toString(value)
    }

    public enum Display: DisplayWitness {
        public typealias Value = RustString

        /// Rust's: the text made a string of its own.
        public static func _toString(_ value: RustString) throws(Panic) -> RustString {
            RustString(value.str)
        }

        public static func fmt(_ value: RustString, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            try Str.Display.fmt(value.str, formatter)
        }
    }

    public enum Debug: DebugWitness {
        public typealias Value = RustString

        public static func fmt(_ value: RustString, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            try Str.Debug.fmt(value.str, formatter)
        }
    }

    public enum Default: DefaultWitness {
        public typealias Value = RustString

        public static func `default`() throws(Panic) -> RustString { RustString() }
    }

    public enum Clone: CloneWitness {
        public typealias Value = RustString

        public static func clone(_ value: RustString, at location: Location) throws(Panic) -> RustString {
            RustString(bytes: value.bytes, cap: Swift.UInt(value.bytes.count))
        }

        /// Rust's, its bytes' `clone_from`: cleared, then the source's pushed, keeping its room
        /// where that is enough.
        public static func cloneFrom(_ value: inout RustString, _ source: RustString, at location: Location) throws(Panic) {
            value.clear()
            try value.pushStr(source.str)
        }
    }

    public enum PartialEq: PartialEqWitness {
        public typealias Value = RustString
        public typealias Other = RustString

        public static func eq(_ value: RustString, _ other: RustString, at location: Location) throws(Panic) -> Swift.Bool {
            value.bytes == other.bytes
        }
    }

    /// `PartialEq<&str> for String`, and its kin that compare a string with text.
    public enum PartialEqStr: PartialEqWitness {
        public typealias Value = RustString
        public typealias Other = Str

        public static func eq(_ value: RustString, _ other: Str, at location: Location) throws(Panic) -> Swift.Bool {
            value.str == other
        }
    }

    /// `PartialEq<String> for str` and `for &str`: text compared with a string.
    public enum StrEq: PartialEqWitness {
        public typealias Value = Str
        public typealias Other = RustString

        public static func eq(_ value: Str, _ other: RustString, at location: Location) throws(Panic) -> Swift.Bool {
            value == other.str
        }
    }
}

/// A `String` orders as the text it holds.
extension RustString: Comparable {
    public static func == (left: RustString, right: RustString) -> Swift.Bool {
        left.bytes == right.bytes
    }

    public static func < (left: RustString, right: RustString) -> Swift.Bool {
        left.bytes.lexicographicallyPrecedes(right.bytes)
    }

    public typealias PartialOrd = Ordered<RustString>
    public typealias Ord = Ordered<RustString>
}

extension RustString {
    /// `String::with_capacity`: an empty string, whose capacity in bytes must fit an `isize`.
    public static func withCapacity(_ capacity: Swift.UInt) throws(Panic) -> RustString {
        guard capacity <= Swift.UInt(Swift.Int.max) else {
            try Panics.raise("capacity overflow", at: StdLocations.current.collections.capacityOverflow)
        }
        return RustString(bytes: [], cap: capacity)
    }

    /// `split_off`: the text from the byte `at` on, taken off this string.
    public func splitOff(_ at: Swift.UInt, at location: Location) throws(Panic) -> RustString {
        guard str.isCharBoundary(at) else { try Panics.raise("assertion failed: self.is_char_boundary(at)", at: location) }
        let start = Swift.Int(at)
        let tail = RustString(bytes: Array(bytes[start...]), cap: Swift.UInt(bytes.count - start))
        bytes.removeSubrange(start...)
        return tail
    }

    /// `String::as_bytes`.
    public func asBytes() -> ArraySlice<UInt8> {
        bytes[...]
    }

    /// `into_bytes`: the text's bytes in the string's buffer.
    public func intoBytes() -> Vec<UInt8> {
        Vec(elements: bytes, growth: .bytes, cap: cap)
    }

    /// `FromStr` of `String`, whose error is `Infallible`: a string of the text.
    public static func fromStr(_ text: Str) -> RustResult<RustString, Never> {
        .ok(RustString(text))
    }
}

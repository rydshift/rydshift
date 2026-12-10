/// `ffi::OsStr` and `ffi::OsString` on Unix: bytes, which need not be UTF-8, in the runtime's
/// vector, whose room grows as a `Vec<u8>`'s does. A borrow of text is a vector of its own of the
/// bytes it views, and a `&mut` of an `OsString` or an `OsStr` is the vector itself. Text becomes
/// one by its UTF-8 bytes.
public enum OsStrs {
    /// A vector of exactly the room of `bytes`, as `to_vec` makes one.
    static func made(_ bytes: [UInt8]) -> Vec<UInt8> {
        Vec(elements: bytes, growth: .bytes)
    }

    /// `OsStr::new` of text, and `AsRef<OsStr>` of a `str`: its UTF-8 bytes.
    public static func ofText(_ text: Str) -> Vec<UInt8> { made(Array(text.bytes)) }

    /// `AsRef<OsStr>` of a `String`.
    public static func ofString(_ text: RustString) -> Vec<UInt8> { made(text.bytes) }

    /// `OsStr::from_bytes` and `from_encoded_bytes_unchecked`: a copy of the bytes a slice views.
    public static func fromBytes(_ bytes: ArraySlice<UInt8>) -> Vec<UInt8> { made(Array(bytes)) }

    /// `as_encoded_bytes`: the bytes, as a slice.
    public static func asEncodedBytes(_ bytes: Vec<UInt8>) -> ArraySlice<UInt8> { bytes.elements[...] }

    /// `OsString::new`.
    public static func new() -> Vec<UInt8> { Vec(growth: .bytes) }

    /// `OsString::with_capacity`.
    public static func withCapacity(_ capacity: Swift.UInt) throws(Panic) -> Vec<UInt8> {
        try Vec.withCapacity(capacity, .bytes)
    }

    /// `to_os_string`, a clone, and `to_owned`: the bytes, in a vector of exactly their room.
    public static func toOsString(_ bytes: Vec<UInt8>) -> Vec<UInt8> { made(bytes.elements) }

    /// `OsString::from(String)`: its bytes in its room.
    public static func fromString(_ text: RustString) -> Vec<UInt8> {
        Vec(elements: text.bytes, growth: .bytes, cap: text.cap)
    }

    /// `OsString::into_string`: the bytes as text in their room, or the bytes back where they are
    /// not UTF-8.
    public static func intoString(_ bytes: Vec<UInt8>) -> RustResult<RustString, Vec<UInt8>> {
        switch RustString.fromUtf8(bytes) {
        case .ok(let text): .ok(text)
        case .err: .err(bytes)
        }
    }

    /// `push` and `extend_from_slice`: room reserved for `extra`, then its bytes.
    public static func push(_ bytes: Vec<UInt8>, _ extra: Vec<UInt8>) throws(Panic) {
        try pushed(bytes, extra.elements[...])
    }

    static func pushed(_ bytes: Vec<UInt8>, _ extra: ArraySlice<UInt8>) throws(Panic) {
        try bytes.reserve(Swift.UInt(extra.count))
        bytes.elements.append(contentsOf: extra)
    }

    /// The room of the vector of the text, as a `Vec<u8>`'s.
    public static func clear(_ bytes: Vec<UInt8>) { bytes.clear() }
    public static func capacity(_ bytes: Vec<UInt8>) -> Swift.UInt { bytes.capacity }
    public static func reserve(_ bytes: Vec<UInt8>, _ additional: Swift.UInt) throws(Panic) { try bytes.reserve(additional) }
    public static func reserveExact(_ bytes: Vec<UInt8>, _ additional: Swift.UInt) throws(Panic) {
        try bytes.reserveExact(additional)
    }
    public static func tryReserve(_ bytes: Vec<UInt8>, _ additional: Swift.UInt) -> RustResult<(), TryReserveError> {
        bytes.tryReserve(additional)
    }
    public static func tryReserveExact(_ bytes: Vec<UInt8>, _ additional: Swift.UInt) -> RustResult<(), TryReserveError> {
        bytes.tryReserveExact(additional)
    }
    public static func shrinkToFit(_ bytes: Vec<UInt8>) { bytes.shrinkToFit() }
    public static func shrinkTo(_ bytes: Vec<UInt8>, _ minimum: Swift.UInt) { bytes.shrinkTo(minimum) }

    /// `into_boxed_os_str`: a box of the bytes, shrunk to what they are, as `into_boxed_slice`
    /// shrinks them.
    public static func intoBoxed(_ bytes: Vec<UInt8>) -> Box<Vec<UInt8>> {
        bytes.shrinkToFit()
        return Box(bytes)
    }

    /// `Box::from` of a borrow: a box of a copy.
    public static func boxed(_ bytes: Vec<UInt8>) -> Box<Vec<UInt8>> { Box(toOsString(bytes)) }

    /// `into_os_string` of a box: the vector of the box's room, which is what it holds.
    public static func fromBoxed(_ boxed: Box<Vec<UInt8>>) -> Vec<UInt8> {
        let bytes = boxed.value
        bytes.cap = Swift.UInt(bytes.elements.count)
        return bytes
    }

    /// `From<Cow<OsStr>>` and `into_owned`: what it owns, or a copy of what it borrows.
    public static func fromCow(_ cow: Cow<Vec<UInt8>, Vec<UInt8>>) -> Vec<UInt8> {
        switch cow {
        case .Owned(let owned): owned
        case .Borrowed(let borrowed): toOsString(borrowed)
        }
    }

    /// `From<Cow<OsStr>> for Box<OsStr>`.
    public static func boxedCow(_ cow: Cow<Vec<UInt8>, Vec<UInt8>>) -> Box<Vec<UInt8>> {
        switch cow {
        case .Owned(let owned): intoBoxed(owned)
        case .Borrowed(let borrowed): boxed(borrowed)
        }
    }

    public static func len(_ bytes: Vec<UInt8>) -> Swift.UInt { bytes.len }

    public static func isEmpty(_ bytes: Vec<UInt8>) -> Swift.Bool { bytes.elements.isEmpty }

    /// `to_str`: the bytes as text, where they are UTF-8.
    public static func toStr(_ bytes: Vec<UInt8>) -> Str? {
        if case .ok(let text) = Str.fromUtf8(bytes.elements[...]) { return text }
        return nil
    }

    /// `TryFrom<&OsStr> for &str`.
    public static func tryIntoStr(_ bytes: Vec<UInt8>) -> RustResult<Str, Utf8Error> {
        Str.fromUtf8(bytes.elements[...])
    }

    /// `to_string_lossy`: the text borrowed where it is all UTF-8, owned with replacements otherwise.
    public static func toStringLossy(_ bytes: Vec<UInt8>) throws(Panic) -> Cow<Str, RustString> {
        try RustString.fromUtf8Lossy(bytes.elements[...])
    }

    public static func isAscii(_ bytes: Vec<UInt8>) -> Swift.Bool { bytes.elements.allSatisfy { value in value < 0x80 } }

    static func lower(_ byte: UInt8) -> UInt8 { (0x41...0x5A).contains(byte) ? byte | 0x20 : byte }
    static func upper(_ byte: UInt8) -> UInt8 { (0x61...0x7A).contains(byte) ? byte & ~0x20 : byte }

    public static func makeAsciiLowercase(_ bytes: Vec<UInt8>) {
        bytes.elements = bytes.elements.map(lower)
    }

    public static func makeAsciiUppercase(_ bytes: Vec<UInt8>) {
        bytes.elements = bytes.elements.map(upper)
    }

    public static func toAsciiLowercase(_ bytes: Vec<UInt8>) -> Vec<UInt8> { made(bytes.elements.map(lower)) }

    public static func toAsciiUppercase(_ bytes: Vec<UInt8>) -> Vec<UInt8> { made(bytes.elements.map(upper)) }

    public static func eqIgnoreAsciiCase(_ bytes: Vec<UInt8>, _ other: Vec<UInt8>) -> Swift.Bool {
        bytes.elements.count == other.elements.count
            && zip(bytes.elements, other.elements).allSatisfy { value, other in lower(value) == lower(other) }
    }

    /// `Slice::try_check_public_boundary`: at either end, beside an ASCII byte, or where UTF-8
    /// starts after it or ends before it.
    static func isBoundary(_ bytes: [UInt8], _ index: Swift.Int) -> Swift.Bool {
        if index == 0 || index == bytes.count { return true }
        if index > bytes.count { return false }
        if bytes[index - 1] < 0x80 || bytes[index] < 0x80 { return true }
        let after = bytes[index..<Swift.min(bytes.count, index + 4)]
        switch Str.fromUtf8(after) {
        case .ok: return true
        case .err(let error) where error.validUpTo() != 0: return true
        case .err: break
        }
        for length in Swift.stride(from: 2, through: Swift.min(4, index), by: 1) {
            if case .ok = Str.fromUtf8(bytes[(index - length)..<index]) { return true }
        }
        return false
    }

    /// `check_public_boundary`, which panics where its caller called it.
    static func checkBoundary(_ bytes: [UInt8], _ index: Swift.UInt, at location: Location) throws(Panic) {
        guard index > Swift.UInt(Swift.Int.max) || !isBoundary(bytes, Swift.Int(index)) else { return }
        let message = "byte index \(index) is not an OsStr boundary"
        try Panics.raise(displayed: Str(bytes: Array(message.utf8)[...]), at: location)
    }

    /// `OsString::truncate` (unstable `os_string_truncate`): a length past the end is ignored.
    public static func truncate(_ bytes: Vec<UInt8>, _ length: Swift.UInt) throws(Panic) {
        guard length <= bytes.len else { return }
        try checkBoundary(bytes.elements, length, at: StdLocations.current.text.osStringTruncateBoundary)
        bytes.truncate(length)
    }

    /// `OsStr::split_at` (unstable `os_str_split_at`).
    public static func splitAt(_ bytes: Vec<UInt8>, _ middle: Swift.UInt) throws(Panic) -> (Vec<UInt8>, Vec<UInt8>) {
        try checkBoundary(bytes.elements, middle, at: StdLocations.current.text.osStrSplitAtBoundary)
        let cut = Swift.Int(middle)
        return (made(Array(bytes.elements[..<cut])), made(Array(bytes.elements[cut...])))
    }

    /// `OsStr::split_at_checked`.
    public static func splitAtChecked(_ bytes: Vec<UInt8>, _ middle: Swift.UInt) -> (Vec<UInt8>, Vec<UInt8>)? {
        guard middle <= Swift.UInt(Swift.Int.max), isBoundary(bytes.elements, Swift.Int(middle)) else { return nil }
        let cut = Swift.Int(middle)
        return (made(Array(bytes.elements[..<cut])), made(Array(bytes.elements[cut...])))
    }

    /// `OsStr::slice_encoded_bytes` (unstable `os_str_slice`): the range checked, then each end.
    public static func sliceEncodedBytes<Bounds: SliceBounds>(_ bytes: Vec<UInt8>, _ range: Bounds) throws(Panic)
        -> Vec<UInt8>
    {
        let positions = try range.positions(bytes.elements.count, at: StdLocations.current.text.osStrSliceRange)
        try checkBoundary(
            bytes.elements, Swift.UInt(positions.lowerBound), at: StdLocations.current.text.osStrSliceStart)
        try checkBoundary(
            bytes.elements, Swift.UInt(positions.upperBound), at: StdLocations.current.text.osStrSliceEnd)
        return made(Array(bytes.elements[positions]))
    }

    /// `[u8]`'s `Ord`.
    static func compare(_ left: [UInt8], _ right: [UInt8]) -> Ordering {
        for (ours, theirs) in zip(left, right) where ours != theirs {
            return ours < theirs ? .Less : .Greater
        }
        return left.count < right.count ? .Less : left.count > right.count ? .Greater : .Equal
    }

    /// `Clone::clone_from` and `ToOwned::clone_into`: cleared, then extended, keeping its room.
    public static func cloneInto(_ source: Vec<UInt8>, _ target: Vec<UInt8>) throws(Panic) {
        let copied = source.elements
        target.clear()
        try pushed(target, copied[...])
    }
}

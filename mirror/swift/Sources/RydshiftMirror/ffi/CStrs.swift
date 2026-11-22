/// `ffi::CStr` and `ffi::CString`: the bytes of a C string, the nul that ends them last, in the
/// runtime's vector. A `CString` owns them in a box, whose room is what they are; a borrow of a C
/// string is a vector of its own of the same bytes.
public enum CStrs {
    /// A vector of exactly the room of `bytes`, as a boxed slice holds them.
    static func made(_ bytes: [UInt8]) -> Vec<UInt8> {
        Vec(elements: bytes, growth: .bytes)
    }

    /// The bytes of `text` before its nul.
    static func content(_ text: Vec<UInt8>) -> ArraySlice<UInt8> {
        text.elements.dropLast()
    }

    /// A `c"..."` literal, whose bytes end with their nul.
    public static func literal(_ bytes: [UInt8]) -> Vec<UInt8> { made(bytes) }

    /// `_from_vec_unchecked`: room for the nul reserved exactly, the nul pushed, and the vector
    /// boxed, which shrinks it to its bytes.
    static func ended(_ bytes: Vec<UInt8>) -> Vec<UInt8> {
        made(bytes.elements + [0])
    }

    /// `CString::new` of what becomes a vector by `Into<Vec<u8>>`: the error gives that vector
    /// back as it was made.
    public static func new(_ bytes: Vec<UInt8>) -> RustResult<Vec<UInt8>, NulError> {
        if let position = bytes.elements.firstIndex(of: 0) {
            return .err(NulError(position: Swift.UInt(position), bytes: bytes))
        }
        return .ok(ended(bytes))
    }

    /// `CString::new` of a borrow of bytes or of text, which Rust copies into a vector with room
    /// for the nul before it looks for one.
    public static func newOfSlice(_ bytes: ArraySlice<UInt8>) -> RustResult<Vec<UInt8>, NulError> {
        let copied = Vec(elements: Array(bytes), growth: .bytes, cap: Swift.UInt(bytes.count) + 1)
        if let position = bytes.firstIndex(of: 0) {
            return .err(NulError(position: Swift.UInt(position - bytes.startIndex), bytes: copied))
        }
        return .ok(ended(copied))
    }

    /// `CString::new` of a `str`.
    public static func newOfText(_ text: Str) -> RustResult<Vec<UInt8>, NulError> {
        newOfSlice(ArraySlice(text.bytes))
    }

    /// `CString::from_vec_with_nul`: the vector boxed where its one nul ends it.
    public static func fromVecWithNul(_ bytes: Vec<UInt8>) -> RustResult<Vec<UInt8>, FromVecWithNulError> {
        switch bytes.elements.firstIndex(of: 0) {
        case .some(let position) where position + 1 == bytes.elements.count:
            return .ok(made(bytes.elements))
        case .some(let position):
            return .err(FromVecWithNulError(interior: Swift.UInt(position), bytes: bytes))
        case .none:
            return .err(FromVecWithNulError(interior: nil, bytes: bytes))
        }
    }

    /// `CString::from(Vec<NonZero<u8>>)`: the bytes, which hold no nul, ended.
    public static func fromNonZero(_ bytes: Vec<UInt8>) -> Vec<UInt8> { ended(bytes) }

    /// `into_bytes`: the box's vector, its nul popped, which keeps the room it had.
    public static func intoBytes(_ text: Vec<UInt8>) -> Vec<UInt8> {
        Vec(elements: Array(content(text)), growth: .bytes, cap: Swift.UInt(text.elements.count))
    }

    /// `into_bytes_with_nul`: the box's vector.
    public static func intoBytesWithNul(_ text: Vec<UInt8>) -> Vec<UInt8> { made(text.elements) }

    /// `as_bytes` and `to_bytes`: the bytes before the nul.
    public static func toBytes(_ text: Vec<UInt8>) -> ArraySlice<UInt8> { content(text) }

    /// `as_bytes_with_nul` and `to_bytes_with_nul`.
    public static func toBytesWithNul(_ text: Vec<UInt8>) -> ArraySlice<UInt8> { text.elements[...] }

    /// `into_string`: the bytes as text in the room `into_bytes` leaves, or the C string made
    /// again of them beside where they stop being UTF-8.
    public static func intoString(_ text: Vec<UInt8>) -> RustResult<RustString, IntoStringError> {
        let bytes = intoBytes(text)
        switch RustString.fromUtf8(bytes) {
        case .ok(let made): return .ok(made)
        case .err(let error): return .err(IntoStringError(inner: ended(bytes), error: error.utf8Error()))
        }
    }

    /// `to_string_lossy`: the text borrowed where it is all UTF-8, owned with replacements
    /// otherwise.
    public static func toStringLossy(_ text: Vec<UInt8>) throws(Panic) -> Cow<Str, RustString> {
        try RustString.fromUtf8Lossy(content(text))
    }

    /// `to_str`: the bytes before the nul as text, or where they stop being UTF-8.
    public static func toStr(_ text: Vec<UInt8>) -> RustResult<Str, Utf8Error> {
        Str.fromUtf8(content(text))
    }

    /// `into_boxed_c_str`, `Box::from(CString)`: a box of the same bytes.
    public static func intoBoxed(_ text: Vec<UInt8>) -> Box<Vec<UInt8>> { Box(made(text.elements)) }

    /// `Box::from(&CStr)`: a box of a copy.
    public static func boxed(_ text: Vec<UInt8>) -> Box<Vec<UInt8>> { Box(made(text.elements)) }

    /// `into_c_string` of a box, and `CString::from(Box<CStr>)`: the box's bytes.
    public static func fromBoxed(_ boxed: Box<Vec<UInt8>>) -> Vec<UInt8> { made(boxed.value.elements) }

    /// `Rc::from` and `Arc::from` of a C string or a borrow of one: a new allocation of its bytes.
    public static func shared(_ text: Vec<UInt8>) -> Rc<Vec<UInt8>> { Rc(made(text.elements)) }

    /// `to_owned` and `CString::from(&CStr)`: a copy.
    public static func toOwned(_ text: Vec<UInt8>) -> Vec<UInt8> { made(text.elements) }

    /// `CString::from(Cow<CStr>)`: what it owns, or a copy of what it borrows.
    public static func fromCow(_ cow: Cow<Vec<UInt8>, Vec<UInt8>>) -> Vec<UInt8> {
        switch cow {
        case .Owned(let owned): owned
        case .Borrowed(let borrowed): toOwned(borrowed)
        }
    }

    /// `Box::from(Cow<CStr>)`.
    public static func boxedCow(_ cow: Cow<Vec<UInt8>, Vec<UInt8>>) -> Box<Vec<UInt8>> {
        Box(fromCow(cow))
    }

    /// `CStr::from_bytes_until_nul`: the bytes up to the first nul, with it.
    public static func fromBytesUntilNul(_ bytes: ArraySlice<UInt8>) -> RustResult<Vec<UInt8>, FromBytesUntilNulError> {
        guard let position = bytes.firstIndex(of: 0) else { return .err(FromBytesUntilNulError()) }
        return .ok(made(Array(bytes[...position])))
    }

    /// `CStr::from_bytes_with_nul`: the bytes where their one nul ends them.
    public static func fromBytesWithNul(_ bytes: ArraySlice<UInt8>) -> RustResult<Vec<UInt8>, FromBytesWithNulError> {
        switch bytes.firstIndex(of: 0) {
        case .some(let position) where position + 1 == bytes.endIndex:
            return .ok(made(Array(bytes)))
        case .some(let position):
            return .err(.InteriorNul(Swift.UInt(position - bytes.startIndex)))
        case .none:
            return .err(.NotNulTerminated)
        }
    }

    /// `count_bytes`: how many bytes come before the nul.
    public static func countBytes(_ text: Vec<UInt8>) -> Swift.UInt { Swift.UInt(text.elements.count - 1) }

    /// `is_empty`: whether the first byte is the nul.
    public static func isEmpty(_ text: Vec<UInt8>) -> Swift.Bool { text.elements.first == 0 }

    /// `<&CStr>::default()` and `CString::default()`: the C string of no bytes.
    public static func empty() -> Vec<UInt8> { made([0]) }

    /// `CString::from_str`: `CString::new` of the text.
    public static func fromStr(_ text: Str) -> RustResult<Vec<UInt8>, NulError> { newOfText(text) }

    /// `nul_position` and `into_vec` of a `NulError`.
    public static func nulPosition(_ error: NulError) -> Swift.UInt { error.position }
    public static func nulErrorIntoVec(_ error: NulError) -> Vec<UInt8> { error.bytes }

    /// `as_bytes` and `into_bytes` of a `FromVecWithNulError`.
    public static func fromVecErrorAsBytes(_ error: FromVecWithNulError) -> ArraySlice<UInt8> { error.bytes.elements[...] }
    public static func fromVecErrorIntoBytes(_ error: FromVecWithNulError) -> Vec<UInt8> { error.bytes }

    /// `into_cstring` and `utf8_error` of an `IntoStringError`.
    public static func intoCString(_ error: IntoStringError) -> Vec<UInt8> { error.inner }
    public static func utf8Error(_ error: IntoStringError) -> Utf8Error { error.error }

    /// `CStr`'s `Debug`, `ByteStr`'s: each `char` of text as `Debug` escapes it, but the ASCII
    /// ones, which `escape_ascii` escapes, and the nul, `\0`; each byte that is not UTF-8 as
    /// `\xhh`. It writes as it goes, with no padding.
    static func debug(_ bytes: ArraySlice<UInt8>, _ formatter: Formatter) throws(Panic) -> FmtResult {
        var written: [UInt8] = [0x22]
        let chunks = Utf8Chunks(bytes)
        while let chunk = try chunks.next() {
            for character in Swift.String(decoding: chunk.valid().bytes, as: UTF8.self).unicodeScalars {
                switch character.value {
                case 0: written.append(contentsOf: Array("\\0".utf8))
                case 1...0x7F: written.append(contentsOf: escapedAscii(UInt8(character.value)))
                default: written.append(contentsOf: Char.escapedDebug(character, quote: "\""))
                }
            }
            for byte in chunk.invalid() {
                written.append(contentsOf: escapedAscii(byte))
            }
        }
        written.append(0x22)
        return try formatter.writeStr(Str(bytes: written[...]))
    }

    /// `u8::escape_ascii`: the escapes of a tab, a return, a newline, a backslash and both quotes,
    /// a printable byte as it is, and any other as `\xhh` in lowercase.
    static func escapedAscii(_ byte: UInt8) -> [UInt8] {
        switch byte {
        case 0x09: return Array("\\t".utf8)
        case 0x0D: return Array("\\r".utf8)
        case 0x0A: return Array("\\n".utf8)
        case 0x5C: return Array("\\\\".utf8)
        case 0x27: return Array("\\'".utf8)
        case 0x22: return Array("\\\"".utf8)
        case 0x20...0x7E: return [byte]
        default:
            let digits = Array("0123456789abcdef".utf8)
            return [0x5C, 0x78, digits[Swift.Int(byte >> 4)], digits[Swift.Int(byte & 0x0F)]]
        }
    }
}

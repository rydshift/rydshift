/// `ffi::c_str::Bytes`, what `CStr::bytes` gives: the C string, its nul last, and where it points
/// into it, stepped up to the nul. What stands for the C string's place, whose address its `Debug`
/// writes, is shared with its clones.
public final class CStrBytes: Iter<UInt8> {
    let text: [UInt8]
    var position: Swift.Int
    let place: CStrPlace

    init(_ text: [UInt8], at position: Swift.Int, in place: CStrPlace) {
        self.text = text
        self.position = position
        self.place = place
    }

    /// The byte it points at, which is the nul where it has none left.
    var pointed: UInt8 { position < text.count ? text[position] : 0 }

    override func nextImpl() throws(Panic) -> UInt8? {
        let byte = pointed
        guard byte != 0 else { return nil }
        position += 1
        return byte
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        pointed == 0 ? (0, 0) : (1, nil)
    }

    /// `strlen` from where it points.
    override func countImpl() throws(Panic) -> Swift.UInt {
        let end = text[position...].firstIndex(of: 0) ?? text.count
        return Swift.UInt(end - position)
    }

    /// The derive's: the same pointer into the same C string.
    public enum Clone: CloneWitness {
        public typealias Value = CStrBytes

        public static func clone(_ value: CStrBytes, at location: Location) throws(Panic) -> CStrBytes {
            CStrBytes(value.text, at: value.position, in: value.place)
        }
    }

    /// The name `type_name` gives the slice of `c_char` its marker points into, where `c_char` is
    /// `i8`, and where it is `u8`.
    public enum SignedChars: TypeName {
        public static func name() -> Str { Str("&[i8]") }
    }

    public enum UnsignedChars: TypeName {
        public static func name() -> Str { Str("&[u8]") }
    }

    /// The derive's, of its pointer, as `fmt::Pointer` writes it, and of its marker.
    public enum Debug<Marked: TypeName>: DebugWitness {
        public typealias Value = CStrBytes

        public static func fmt(_ value: CStrBytes, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let at = Swift.UInt(bitPattern: Unmanaged.passUnretained(value.place).toOpaque())
                &+ Swift.UInt(value.position)
            return try Formatter.debugStruct(
                formatter, Str("Bytes"),
                [
                    (Str("ptr"), DynDebug { (field: Formatter) throws(Panic) in try field.pointer(at) }),
                    (
                        Str("phantom"),
                        DynDebug { (field: Formatter) throws(Panic) in
                            try PhantomData.Debug<Marked>.fmt(PhantomData(), field)
                        }
                    ),
                ])
        }
    }
}

/// What stands for the place of the C string a `CStrBytes` points into.
final class CStrPlace {}

extension CStrs {
    /// `CStr::bytes`.
    public static func bytes(_ text: Vec<UInt8>) -> CStrBytes {
        CStrBytes(text.elements, at: 0, in: CStrPlace())
    }

    /// `Index<RangeFrom<usize>> for CStr`: the C string from the range's start, which must fall
    /// before the end of its nul. `Index::index` tracks its caller, so a start past the nul panics
    /// where the C string is indexed, `location`.
    public static func index(_ text: Vec<UInt8>, _ range: RustRangeFrom<Swift.UInt>, at location: Location) throws(Panic)
        -> Vec<UInt8>
    {
        let length = Swift.UInt(text.elements.count)
        guard range.start < length else {
            let message = "index out of bounds: the len is \(length) but the index is \(range.start)"
            try Panics.raise(displayed: Str(bytes: Array(message.utf8)[...]), at: location)
        }
        return made(Array(text.elements[Swift.Int(range.start)...]))
    }

    /// `Index<RangeFrom<usize>> for CStr`, through a bound.
    public enum IndexFrom: IndexWitness {
        public static func index(_ value: Vec<UInt8>, _ index: RustRangeFrom<Swift.UInt>, at location: Location)
            throws(Panic) -> Vec<UInt8>
        {
            try CStrs.index(value, index, at: location)
        }
    }
}

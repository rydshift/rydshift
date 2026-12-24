/// Owned conversions that hand a buffer on, for a program that reads where text or bytes lie: what
/// one makes lies where the buffer it was made of did, as Rust's reuses the allocation. A vector's
/// elements lie in a place of their own, so one made of a string's buffer is given the place its
/// text lay at. Text lies where the storage of its bytes does, so a string made of a vector's
/// buffer holds its bytes in storage of their own, kept in a table beside the place the vector's
/// elements lay at for as long as anything holds that storage: the string, the box it hands its
/// buffer to, or text borrowed of either, as Rust's allocation lives until the last of them.
final class OwnedTextPlaces: @unchecked Sendable {
    // Shared across threads safely: `owned` and `sweepAt` are read and written under `monitor`.
    static let shared = OwnedTextPlaces()
    private let monitor = Monitor()
    private var owned: [Swift.UInt: Owned] = [:]
    /// How many entries the table may hold before the stale ones are let go of.
    private var sweepAt = 64

    private struct Owned {
        /// The storage of the bytes, which lies where the entry is kept while anything holds it.
        weak var storage: AnyObject?
        /// Where the byte at index 0 lies in the program.
        let place: PlaceAddress
    }

    /// `bytes`, in storage of their own whose byte at index 0 lies at `place` for as long as
    /// anything holds that storage.
    func placed(_ bytes: [UInt8], at place: PlaceAddress) -> [UInt8] {
        let storage = ContiguousArray(bytes)
        // A contiguous array is frozen with its storage object as its one field.
        let object = Memory.recast(storage, to: AnyObject.self)
        // An array made of a contiguous one holds the same storage.
        let made = Array(storage)
        guard let base = OwnedTextPlaces.base(made), base == OwnedTextPlaces.base(storage) else { return made }
        monitor.locked {
            if owned.count >= sweepAt {
                owned = owned.filter { (_, entry) in entry.storage != nil }
                sweepAt = Swift.max(64, owned.count * 2)
            }
            owned[base] = Owned(storage: object, place: place)
        }
        return made
    }

    /// Where the byte at `index` of the storage that lies at `base` in Swift lies in the program,
    /// while anything holds that storage.
    func lying(_ base: Swift.UInt, _ index: Swift.UInt) -> Swift.UInt? {
        monitor.locked { () -> Swift.UInt? in
            guard let entry = owned[base] else { return nil }
            guard entry.storage != nil else {
                owned[base] = nil
                return nil
            }
            return entry.place.address &+ index
        }
    }

    /// Where index 0 of the storage of `bytes` lies in Swift, where they have storage.
    private static func base<Bytes: Collection<UInt8>>(_ bytes: Bytes) -> Swift.UInt? {
        bytes.withContiguousStorageIfAvailable { (buffer) -> Swift.UInt? in
            buffer.baseAddress.map { Swift.UInt(bitPattern: $0) }
        } ?? nil
    }

    /// The text of `vector`'s bytes lies where its elements do, for as long as their storage lives.
    static func placeText(of vector: Vec<UInt8>) {
        if vector.storedElements.isEmpty { return }
        let place = vector.elementPlace(0, ElementRow(1, 1))
        vector.storedElements = shared.placed(vector.storedElements, at: place)
    }
}

extension RustString {
    /// Where `text` lies, as a place that keeps its storage, so no other storage comes to lie there.
    static func textPlace(_ text: Str) -> PlaceAddress? {
        guard let address = text.placedAt else { return nil }
        let kept = ManagedBuffer<Str, Swift.UInt8>.create(minimumCapacity: 0) { _ in text }
        return PlaceAddress(kept, dangling: address)
    }

    /// Where the bytes of operating-system text or of a C string lie: where their text does.
    static func bytesTextPlace(_ bytes: Vec<UInt8>) -> PlaceAddress? {
        textPlace(Str(bytes: bytes.elements[...]))
    }

    /// Where the elements of a vector of bytes lie; none where it holds none, as Rust's dangles.
    static func elementsPlace(_ vector: Vec<UInt8>) -> PlaceAddress? {
        vector.elements.isEmpty ? nil : vector.elementPlace(0, ElementRow(1, 1))
    }

    /// `vector`, made of a buffer that lies at `place`: its elements, and the text of its bytes,
    /// lie there.
    static func keptBytes(_ vector: Vec<UInt8>, at place: PlaceAddress?) -> Vec<UInt8> {
        guard let place else { return vector }
        let lying = ElementLying()
        lying.lying = place
        lying.spanned = Swift.Int(clamping: vector.cap ?? Swift.UInt(vector.elements.count))
        vector.elementsLying = lying
        OwnedTextPlaces.placeText(of: vector)
        return vector
    }

    /// `vector`, made of the buffer of `string`: it lies where the string's text did.
    static func keptBytes(_ vector: Vec<UInt8>, of string: RustString) -> Vec<UInt8> {
        keptBytes(vector, at: textPlace(string.str))
    }

    /// `string`, made of a buffer that lies at `place`: its text lies there.
    static func keptString(_ string: RustString, at place: PlaceAddress?) -> RustString {
        guard let place, !string.bytes.isEmpty else { return string }
        string.bytes = OwnedTextPlaces.shared.placed(string.bytes, at: place)
        return string
    }

    /// `into_bytes` and `Vec::from`, where the buffer lies.
    public static func placedIntoBytes(_ string: RustString) -> Vec<UInt8> {
        keptBytes(string.intoBytes(), of: string)
    }

    /// `String::from_utf8`: the string where the vector's buffer lies, or the vector back in the error.
    public static func placedFromUtf8(_ vector: Vec<UInt8>) -> RustResult<RustString, FromUtf8Error> {
        switch fromUtf8(vector) {
        case .ok(let made): .ok(keptString(made, at: elementsPlace(vector)))
        case .err(let error): .err(error)
        }
    }

    /// `String::from_utf8_unchecked`, where the vector's buffer lies.
    public static func placedFromUtf8Unchecked(_ vector: Vec<UInt8>) -> RustString {
        keptString(fromUtf8Unchecked(vector), at: elementsPlace(vector))
    }

    /// `<str>::into_string` of a box: the string, where the box's text lay.
    public static func placedIntoString(_ boxed: Box<Str>) -> RustString {
        keptString(intoString(boxed), at: textPlace(boxed.value))
    }
}

extension StringIntoVec {
    /// `From<String> for Vec<u8>`, where the string's buffer lies.
    public enum Placed: FromWitness {
        public typealias Value = Vec<UInt8>
        public typealias Source = RustString

        public static func from(_ value: RustString) throws(Panic) -> Vec<UInt8> {
            RustString.placedIntoBytes(value)
        }
    }
}

extension StringTryFromVec {
    /// `TryFrom<Vec<u8>> for String`, where the vector's buffer lies.
    public enum Placed: TryFromWitness {
        public typealias Value = RustString
        public typealias Source = Vec<UInt8>
        public typealias Error = FromUtf8Error

        public static func tryFrom(_ value: Vec<UInt8>) throws(Panic) -> RustResult<RustString, FromUtf8Error> {
            RustString.placedFromUtf8(value)
        }

        public static func _dropError(_ error: FromUtf8Error) throws(Panic) {}
    }
}

extension OsStrs {
    /// `OsString::from` and `PathBuf::from` of a `String`: its buffer, where it lies.
    public static func placedFromString(_ text: RustString) -> Vec<UInt8> {
        RustString.keptBytes(fromString(text), of: text)
    }

    /// `OsString::into_string`: a string where the buffer lies, or the same bytes back.
    public static func placedIntoString(_ bytes: Vec<UInt8>) -> RustResult<RustString, Vec<UInt8>> {
        switch intoString(bytes) {
        case .ok(let text): .ok(RustString.keptString(text, at: RustString.bytesTextPlace(bytes)))
        case .err(let same): .err(same)
        }
    }

    /// `From<String>`, where its buffer lies.
    public enum PlacedFromString: FromWitness {
        public static func from(_ value: RustString) throws(Panic) -> Vec<UInt8> { OsStrs.placedFromString(value) }
    }
}

extension CStrs {
    /// `CString::from_vec_with_nul`: the C string, in the vector's buffer.
    public static func placedFromVecWithNul(_ bytes: Vec<UInt8>) -> RustResult<Vec<UInt8>, FromVecWithNulError> {
        switch fromVecWithNul(bytes) {
        case .ok(let text): .ok(RustString.keptBytes(text, at: RustString.elementsPlace(bytes)))
        case .err(let error): .err(error)
        }
    }

    /// `CString::into_bytes`: the bytes before the nul, in the C string's buffer.
    public static func placedIntoBytes(_ text: Vec<UInt8>) -> Vec<UInt8> {
        RustString.keptBytes(intoBytes(text), at: RustString.bytesTextPlace(text))
    }

    /// `CString::into_bytes_with_nul`: every byte, in the C string's buffer.
    public static func placedIntoBytesWithNul(_ text: Vec<UInt8>) -> Vec<UInt8> {
        RustString.keptBytes(intoBytesWithNul(text), at: RustString.bytesTextPlace(text))
    }

    /// `CString::into_string`: a string in the C string's buffer, or the C string back in the error.
    public static func placedIntoString(_ text: Vec<UInt8>) -> RustResult<RustString, IntoStringError> {
        switch RustString.placedFromUtf8(placedIntoBytes(text)) {
        case .ok(let made): .ok(made)
        case .err(let error):
            .err(IntoStringError(inner: placedIntoBytesWithNul(text), error: error.utf8Error()))
        }
    }

    /// `From<CString> for Vec<u8>`, in the C string's buffer.
    public enum PlacedIntoVec: FromWitness {
        public static func from(_ value: Vec<UInt8>) throws(Panic) -> Vec<UInt8> { CStrs.placedIntoBytes(value) }
    }

    /// `TryFrom<CString> for String`, in the C string's buffer.
    public enum PlacedIntoString: TryFromWitness {
        public typealias Error = IntoStringError

        public static func tryFrom(_ value: Vec<UInt8>) throws(Panic) -> RustResult<RustString, IntoStringError> {
            CStrs.placedIntoString(value)
        }

        public static func _dropError(_ error: IntoStringError) throws(Panic) {}
    }
}

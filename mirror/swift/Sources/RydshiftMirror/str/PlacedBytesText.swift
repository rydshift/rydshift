/// Text made of bytes whose places the program reads lies where those bytes do, as Rust's does. Swift's
/// text lies where the storage of its bytes does, so that storage is kept in a table by where it lies
/// in Swift, beside the place of the byte the text was made from: a piece of the text is a slice of
/// the same storage, and lies as far past that place. One entry is kept for each run of bytes the
/// program has, and one whose place nothing holds any longer is stale.
final class BytesTextPlaces: @unchecked Sendable {
    // Shared across threads safely: `placed` and `sweepAt` are read and written under `monitor`.
    static let shared = BytesTextPlaces()
    private let monitor = Monitor()
    private var placed: [Swift.UInt: Placed] = [:]
    /// How many entries the table may hold before the stale ones are let go of.
    private var sweepAt = 64

    private struct Placed {
        /// The bytes, kept so that no other storage comes to lie where theirs does.
        let bytes: ArraySlice<UInt8>
        /// The storage of the place of the byte at index 0 of the bytes' storage.
        weak var storage: AnyObject?
        /// That place's offset into it, and where it lies where it is no object's.
        let origin: Swift.UInt
        let dangling: Swift.UInt?
    }

    /// `bytes`, the first of which lies at `first`, made text.
    func text(_ bytes: ArraySlice<UInt8>, at first: PlaceAddress) -> Str {
        let text = Str(bytes: bytes)
        guard let start = text.lying else { return text }
        let index = Swift.UInt(bitPattern: bytes.startIndex)
        let origin = first.offset &- index
        monitor.locked {
            if placed.count >= sweepAt {
                placed = placed.filter { (_, entry) in entry.storage != nil }
                sweepAt = Swift.max(64, placed.count * 2)
            }
            // The same run of the program's bytes made text of storage Swift has moved them out of.
            placed = placed.filter { (_, entry) in
                !(entry.storage === first.storage && entry.origin == origin)
            }
            placed[start &- index] = Placed(
                bytes: bytes, storage: first.storage, origin: origin, dangling: first.dangling)
        }
        return text
    }

    /// Where the byte at `index` of the storage that lies at `base` in Swift lies in the program,
    /// where text was made of that storage.
    func lying(_ base: Swift.UInt, _ index: Swift.UInt) -> Swift.UInt? {
        monitor.locked { () -> Swift.UInt? in
            guard let entry = placed[base] else { return nil }
            guard let storage = entry.storage else {
                placed[base] = nil
                return nil
            }
            return PlaceAddress(storage, offset: entry.origin &+ index, dangling: entry.dangling).address
        }
    }
}

extension Str {
    /// `str::from_utf8` of bytes whose places the program reads: the text, where they lie, or
    /// where they stop being UTF-8.
    public static func placedFromUtf8(_ bytes: MutSlice<UInt8>) -> RustResult<Str, Utf8Error> {
        let shared = bytes.shared
        if let error = utf8Error(shared) { return .err(error) }
        return .ok(placed(shared, of: bytes))
    }

    /// `str::from_utf8_unchecked`, whose caller guarantees valid UTF-8: the text, where the bytes lie.
    public static func placedFromUtf8Unchecked(_ bytes: MutSlice<UInt8>) -> Str {
        placed(bytes.shared, of: bytes)
    }

    /// `String::from_utf8_lossy`: text that is all valid is borrowed where the bytes lie.
    public static func placedFromUtf8Lossy(_ bytes: MutSlice<UInt8>) throws(Panic) -> Cow<Str, RustString> {
        try RustString.fromUtf8Lossy(placed(bytes.shared, of: bytes).bytes)
    }

    /// `<[u8]>::utf8_chunks`: each run of valid UTF-8 lies where its bytes do.
    public static func placedUtf8Chunks(_ bytes: MutSlice<UInt8>) -> Utf8Chunks {
        Utf8Chunks(placed(bytes.shared, of: bytes).bytes)
    }

    /// `shared`, the bytes `bytes` views, as text that lies where they do.
    static func placed(_ shared: ArraySlice<UInt8>, of bytes: MutSlice<UInt8>) -> Str {
        guard let first = bytes.elementPlace(bytes.start, ElementRow(1, 1)) else {
            return Str(bytes: shared)
        }
        return BytesTextPlaces.shared.text(shared, at: first)
    }
}

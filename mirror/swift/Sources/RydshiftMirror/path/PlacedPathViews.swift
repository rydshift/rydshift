/// Operating-system text, paths and C strings for a program that reads where text lies. A view is a
/// vector of its own, so the bytes it views are kept beside it, a slice of their own storage, and
/// the text `to_str` and `to_string_lossy` give of a view is that slice: it lies where the bytes it
/// views do, as Rust's does. One entry is kept for each view, and one whose view is gone is stale.
final class ViewedBytes: @unchecked Sendable {
    // Shared across threads safely: `viewed` and `sweepAt` are read and written under `monitor`.
    static let shared = ViewedBytes()
    private let monitor = Monitor()
    private var viewed: [ObjectIdentifier: Viewed] = [:]
    /// How many entries the table may hold before the stale ones are let go of.
    private var sweepAt = 64

    private struct Viewed {
        weak var view: Vec<UInt8>?
        /// The bytes the view views, in their own storage.
        let source: ArraySlice<UInt8>
    }

    /// `view`, whose bytes are those of `source`, kept beside them.
    func kept(_ view: Vec<UInt8>, _ source: ArraySlice<UInt8>) -> Vec<UInt8> {
        monitor.locked {
            if viewed.count >= sweepAt {
                viewed = viewed.filter { (_, entry) in entry.view != nil }
                sweepAt = Swift.max(64, viewed.count * 2)
            }
            viewed[ObjectIdentifier(view)] = Viewed(view: view, source: source)
        }
        return view
    }

    /// The bytes `view` views, where it was kept beside them and holds as many still.
    func source(of view: Vec<UInt8>) -> ArraySlice<UInt8>? {
        monitor.locked { () -> ArraySlice<UInt8>? in
            guard let entry = viewed[ObjectIdentifier(view)], entry.view === view,
                entry.source.count == view.elements.count
            else { return nil }
            return entry.source
        }
    }

    /// `part`, the bytes `range` of `whole`, kept beside those `whole` views, where it views any.
    func part(_ part: Vec<UInt8>, of whole: Vec<UInt8>, at range: Range<Swift.Int>) -> Vec<UInt8> {
        guard let source = source(of: whole) else { return part }
        let first = source.startIndex
        return kept(part, source[(first + range.lowerBound)..<(first + range.upperBound)])
    }

    /// The text `bytes` view, where they view any, else their own.
    func text(_ bytes: Vec<UInt8>) -> ArraySlice<UInt8> {
        source(of: bytes) ?? bytes.elements[...]
    }
}

extension OsStrs {
    /// `OsStr::new` and `AsRef<OsStr>` of text: its UTF-8, kept beside the text.
    public static func placedOfText(_ text: Str) -> Vec<UInt8> {
        ViewedBytes.shared.kept(ofText(text), text.bytes)
    }

    /// Of a `String`: its UTF-8, kept beside its buffer.
    public static func placedOfString(_ text: RustString) -> Vec<UInt8> {
        ViewedBytes.shared.kept(ofString(text), text.bytes[...])
    }

    /// `OsStr::from_bytes` and `from_encoded_bytes_unchecked`: the bytes, kept beside them as text
    /// that lies where they do.
    public static func placedFromBytes(_ bytes: MutSlice<UInt8>) -> Vec<UInt8> {
        let shared = bytes.shared
        return ViewedBytes.shared.kept(fromBytes(shared), Str.placed(shared, of: bytes).bytes)
    }

    /// `to_str`: the text the bytes are, where the bytes they view lie.
    public static func placedToStr(_ bytes: Vec<UInt8>) -> Str? {
        if case .ok(let text) = Str.fromUtf8(ViewedBytes.shared.text(bytes)) { return text }
        return nil
    }

    /// `TryFrom<&OsStr> for &str`.
    public static func placedTryIntoStr(_ bytes: Vec<UInt8>) -> RustResult<Str, Utf8Error> {
        Str.fromUtf8(ViewedBytes.shared.text(bytes))
    }

    /// `TryFrom<&OsStr> for &str`, where the bytes the view views lie.
    public enum PlacedTryIntoStr: TryFromWitness {
        public typealias Error = Utf8Error

        public static func tryFrom(_ value: Vec<UInt8>) throws(Panic) -> RustResult<Str, Utf8Error> {
            OsStrs.placedTryIntoStr(value)
        }

        public static func _dropError(_ error: Utf8Error) throws(Panic) {}
    }

    /// `to_string_lossy`: text that is all valid borrowed where the bytes they view lie.
    public static func placedToStringLossy(_ bytes: Vec<UInt8>) throws(Panic) -> Cow<Str, RustString> {
        try RustString.fromUtf8Lossy(ViewedBytes.shared.text(bytes))
    }

    /// `OsStr::split_at`: each half kept beside what it views.
    public static func placedSplitAt(_ bytes: Vec<UInt8>, _ middle: Swift.UInt) throws(Panic) -> (Vec<UInt8>, Vec<UInt8>) {
        let (before, after) = try splitAt(bytes, middle)
        return halves(bytes, before, after)
    }

    /// `OsStr::split_at_checked`.
    public static func placedSplitAtChecked(_ bytes: Vec<UInt8>, _ middle: Swift.UInt) -> (Vec<UInt8>, Vec<UInt8>)? {
        guard let (before, after) = splitAtChecked(bytes, middle) else { return nil }
        return halves(bytes, before, after)
    }

    /// `before` and `after`, the halves of `bytes`, each kept beside what it views.
    static func halves(_ bytes: Vec<UInt8>, _ before: Vec<UInt8>, _ after: Vec<UInt8>) -> (Vec<UInt8>, Vec<UInt8>) {
        let cut = before.elements.count
        let views = ViewedBytes.shared
        return (
            views.part(before, of: bytes, at: 0..<cut),
            views.part(after, of: bytes, at: cut..<bytes.elements.count)
        )
    }

    /// `OsStr::slice_encoded_bytes`: the range, kept beside what it views; its bounds, already
    /// checked, are read again.
    public static func placedSliceEncodedBytes<Bounds: SliceBounds>(_ bytes: Vec<UInt8>, _ range: Bounds) throws(Panic)
        -> Vec<UInt8>
    {
        let sliced = try sliceEncodedBytes(bytes, range)
        let positions = try range.positions(bytes.elements.count, at: StdLocations.current.text.osStrSliceRange)
        return ViewedBytes.shared.part(sliced, of: bytes, at: positions)
    }
}

extension Paths {
    /// The components of `path`, whose names are kept beside the text it views.
    static func viewed(_ path: Vec<UInt8>) -> PathComponents {
        let components = PathComponents(path)
        components.viewing = ViewedBytes.shared.source(of: path)
        return components
    }

    public static func placedComponents(_ path: Vec<UInt8>) -> PathComponents { viewed(path) }

    public static func placedIter(_ path: Vec<UInt8>) -> PathIter { PathIter(viewed(path)) }

    public static func placedAncestors(_ path: Vec<UInt8>) -> PathAncestors {
        PathAncestors(path, parentOf: placedParent)
    }

    /// `parent`, which starts where the path does.
    public static func placedParent(_ path: Vec<UInt8>) -> Vec<UInt8>? {
        parent(path).map { above in ViewedBytes.shared.part(above, of: path, at: 0..<above.elements.count) }
    }

    public static func placedFileName(_ path: Vec<UInt8>) -> Vec<UInt8>? {
        guard let (start, name) = fileNameAt(path) else { return nil }
        return ViewedBytes.shared.part(OsStrs.made(name), of: path, at: start..<(start + name.count))
    }

    /// `file_stem`, which starts where the name does.
    public static func placedFileStem(_ path: Vec<UInt8>) -> Vec<UInt8>? {
        guard let (start, _) = fileNameAt(path), let stem = fileStem(path) else { return nil }
        return ViewedBytes.shared.part(stem, of: path, at: start..<(start + stem.elements.count))
    }

    /// `file_prefix`, which starts where the name does.
    public static func placedFilePrefix(_ path: Vec<UInt8>) -> Vec<UInt8>? {
        guard let (start, _) = fileNameAt(path), let prefix = filePrefix(path) else { return nil }
        return ViewedBytes.shared.part(prefix, of: path, at: start..<(start + prefix.elements.count))
    }

    /// `extension`, which ends where the name does.
    public static func placedExtension(_ path: Vec<UInt8>) -> Vec<UInt8>? {
        guard let (start, name) = fileNameAt(path), let extended = `extension`(path) else { return nil }
        let end = start + name.count
        return ViewedBytes.shared.part(extended, of: path, at: (end - extended.elements.count)..<end)
    }

    public static func placedStripPrefix(_ path: Vec<UInt8>, _ base: Vec<UInt8>) -> RustResult<Vec<UInt8>, StripPrefixError> {
        guard let left = after(viewed(path), PathComponents(base), fromBack: false) else {
            return .err(StripPrefixError())
        }
        return .ok(left.asPath())
    }

    /// `trim_prefix`: what is left past `base`, or the whole path where it does not start with it.
    public static func placedTrimPrefix(_ path: Vec<UInt8>, _ base: Vec<UInt8>) -> Vec<UInt8> {
        after(viewed(path), PathComponents(base), fromBack: false)?.asPath() ?? path
    }

    /// `trim_trailing_sep`, which starts where the path does.
    public static func placedTrimTrailingSep(_ path: Vec<UInt8>) -> Vec<UInt8> {
        let trimmed = trimTrailingSep(path)
        if trimmed === path { return path }
        return ViewedBytes.shared.part(trimmed, of: path, at: 0..<trimmed.elements.count)
    }
}

extension CStrs {
    /// `CStr::from_bytes_with_nul` of bytes whose places the program reads: the C string, kept
    /// beside them as text that lies where they do.
    public static func placedFromBytesWithNul(_ bytes: MutSlice<UInt8>) -> RustResult<Vec<UInt8>, FromBytesWithNulError> {
        let shared = bytes.shared
        switch fromBytesWithNul(shared) {
        case .ok(let text): return .ok(ViewedBytes.shared.kept(text, Str.placed(shared, of: bytes).bytes))
        case .err(let error): return .err(error)
        }
    }

    /// `CStr::from_bytes_until_nul`: the bytes up to the first nul, with it, kept beside them.
    public static func placedFromBytesUntilNul(_ bytes: MutSlice<UInt8>)
        -> RustResult<Vec<UInt8>, FromBytesUntilNulError>
    {
        let shared = bytes.shared
        switch fromBytesUntilNul(shared) {
        case .ok(let text):
            let placed = Str.placed(shared, of: bytes).bytes
            return .ok(ViewedBytes.shared.kept(text, placed.prefix(text.elements.count)))
        case .err(let error): return .err(error)
        }
    }

    /// The bytes before the nul of `text`, of the text it views where it views any.
    static func viewedContent(_ text: Vec<UInt8>) -> ArraySlice<UInt8> {
        ViewedBytes.shared.text(text).dropLast()
    }

    /// `to_str`: the bytes before the nul as text, where those it views lie.
    public static func placedToStr(_ text: Vec<UInt8>) -> RustResult<Str, Utf8Error> {
        Str.fromUtf8(viewedContent(text))
    }

    /// `to_string_lossy`: text that is all valid borrowed where the bytes it views lie.
    public static func placedToStringLossy(_ text: Vec<UInt8>) throws(Panic) -> Cow<Str, RustString> {
        try RustString.fromUtf8Lossy(viewedContent(text))
    }
}

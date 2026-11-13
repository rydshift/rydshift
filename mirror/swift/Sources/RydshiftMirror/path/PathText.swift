/// What an `OsStr`, and so a `Path`, writes: its `Debug` is Rust's `Utf8Chunks::debug`, text with
/// each `char` escaped as text's `Debug` escapes it and each byte that is not UTF-8 as `\xHH`; its
/// `display` is `ByteStr`'s, each run of bytes that are not UTF-8 one U+FFFD, cut to the precision
/// and padded to the width in `char`s. Each is written by the calls Rust's makes.
enum PathText {
    static let replacement = Array("\u{FFFD}".utf8)

    static func debug(_ bytes: ArraySlice<UInt8>, _ formatter: Formatter) throws(Panic) -> FmtResult {
        if case .err(let error) = try formatter.writeChar("\"") { return .err(error) }
        let chunks = Utf8Chunks(bytes)
        while let chunk = try chunks.next() {
            var plain: [UInt8] = []
            for character in Swift.String(decoding: chunk.valid().bytes, as: UTF8.self).unicodeScalars {
                let escaped = Char.escapedDebug(character, quote: "\"")
                if escaped == Char.utf8(character) {
                    plain.append(contentsOf: escaped)
                    continue
                }
                if case .err(let error) = try formatter.writeStr(Str(bytes: plain[...])) { return .err(error) }
                plain.removeAll(keepingCapacity: true)
                for byte in escaped {
                    if case .err(let error) = try formatter.writeChar(Unicode.Scalar(byte)) { return .err(error) }
                }
            }
            if case .err(let error) = try formatter.writeStr(Str(bytes: plain[...])) { return .err(error) }
            for byte in chunk.invalid() {
                if case .err(let error) = try formatter.writeStr(Str("\\x")) { return .err(error) }
                let digits = Array(Swift.String(byte, radix: 16, uppercase: true).utf8)
                if digits.count < 2, case .err(let error) = try formatter.sink.writeChar("0") { return .err(error) }
                if case .err(let error) = try formatter.writeStr(Str(bytes: digits[...])) { return .err(error) }
            }
        }
        return try formatter.writeChar("\"")
    }

    /// Each chunk of `bytes`: its valid text, then U+FFFD where invalid bytes end it.
    static func emit(_ bytes: ArraySlice<UInt8>, _ formatter: Formatter) throws(Panic) -> FmtResult {
        let chunks = Utf8Chunks(bytes)
        while let chunk = try chunks.next() {
            if case .err(let error) = try formatter.writeStr(chunk.valid()) { return .err(error) }
            if !chunk.invalid().isEmpty,
                case .err(let error) = try formatter.writeStr(Str(bytes: replacement[...]))
            {
                return .err(error)
            }
        }
        return .ok(())
    }

    /// How many bytes the precision keeps, and how many `char`s they write.
    static func truncated(_ bytes: ArraySlice<UInt8>, _ precision: Swift.Int?) throws(Panic) -> (Swift.Int, Swift.Int) {
        let chunks = Utf8Chunks(bytes)
        guard let precision else {
            var width = 0
            while let chunk = try chunks.next() {
                width += Utf8.characters(chunk.valid().bytes) + (chunk.invalid().isEmpty ? 0 : 1)
            }
            return (bytes.count, width)
        }
        if precision == 0 { return (0, 0) }
        var remaining = precision
        var width = 0
        var offset = 0
        while let chunk = try chunks.next() {
            let valid = chunk.valid().bytes
            let characters = Utf8.characters(valid)
            if characters >= remaining {
                return (offset + Utf8.prefix(Array(valid), characters: remaining).count, precision)
            }
            offset += valid.count
            width += characters
            remaining -= characters
            if !chunk.invalid().isEmpty {
                offset += chunk.invalid().count
                width += 1
                remaining -= 1
                if remaining == 0 { return (offset, precision) }
            }
        }
        return (bytes.count, width)
    }

    static func display(_ bytes: ArraySlice<UInt8>, _ formatter: Formatter) throws(Panic) -> FmtResult {
        let width = formatter.width ?? 0
        if width == 0 && formatter.precision == nil { return try emit(bytes, formatter) }
        let (length, shown) = try truncated(bytes, formatter.precision)
        let after: Swift.Int
        switch try formatter.padding(Swift.max(0, width - shown), .left) {
        case .ok(let count): after = count
        case .err(let error): return .err(error)
        }
        if case .err(let error) = try emit(bytes.prefix(length), formatter) { return .err(error) }
        return try formatter.fills(after)
    }
}

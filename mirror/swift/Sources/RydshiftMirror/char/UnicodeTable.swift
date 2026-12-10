// Lookups in the Unicode tables generated from Rust's own answers (`UnicodeTables.swift`), and
// the decoding of the compact text each table is generated as.

enum UnicodeTable {
    /// The numbers of `text`: each in base 36, between commas. The generator writes only
    /// numbers that read back, so one that does not is a defect of the generator.
    static func numbers(_ text: Swift.String) -> [Int32] {
        text.split(separator: ",").map { number in
            guard let parsed = Int32(number, radix: 36) else {
                fatalError("rydshift: a unicode table number did not read back")
            }
            return parsed
        }
    }

    /// Ranges written as the gap from the last range's end to each first, and each one's span.
    static func rangesFrom(_ text: Swift.String) -> [Int32] {
        let encoded = numbers(text)
        var ranges: [Int32] = []
        ranges.reserveCapacity(encoded.count)
        var previous: Int32 = 0
        for index in stride(from: 0, to: encoded.count - 1, by: 2) {
            let first = previous + encoded[index]
            previous = first + encoded[index + 1]
            ranges.append(first)
            ranges.append(previous)
        }
        return ranges
    }

    /// Runs written as the gap from the last run's end to each first, its span, its step and
    /// what it adds.
    static func runsFrom(_ text: Swift.String) -> [Int32] {
        let encoded = numbers(text)
        var runs: [Int32] = []
        runs.reserveCapacity(encoded.count)
        var previous: Int32 = 0
        for index in stride(from: 0, to: encoded.count - 3, by: 4) {
            let first = previous + encoded[index]
            previous = first + encoded[index + 1]
            runs.append(first)
            runs.append(previous)
            runs.append(encoded[index + 2])
            runs.append(encoded[index + 3])
        }
        return runs
    }

    /// Expansions, written as they are held.
    static func expansionsFrom(_ text: Swift.String) -> [Int32] {
        numbers(text)
    }

    /// Whether `code` is in `ranges`, sorted pairs of the first and the last code point of each.
    static func contains(_ ranges: [Int32], _ code: Int32) -> Bool {
        var low = 0
        var high = ranges.count / 2 - 1
        while low <= high {
            let middle = (low + high) / 2
            if code < ranges[middle * 2] {
                high = middle - 1
            } else if code > ranges[middle * 2 + 1] {
                low = middle + 1
            } else {
                return true
            }
        }
        return false
    }
}

// What the replays of the native oracles share: the comparisons every element of a case answers
// with, as `tooling/oracles/std_oracle`'s `src/oracle/comparisons.rs` makes them, what the case saw
// of them, and the tally of results that agree with Rust's.

#if canImport(Glibc)
    import Glibc
#else
    import Darwin
#endif
import RydshiftMirror

public let fnvOffset: UInt32 = 0x811c_9dc5
public let fnvPrime: UInt32 = 0x0100_0193
public let keyCall: UInt32 = 0xffff_ffff
public let keyDrop: UInt32 = 0xffff_fffe

public struct Element {
    public let key: Int
    public let id: Int

    public init(key: Int, id: Int) {
        self.key = key
        self.id = id
    }
}

/// What a case's comparisons saw, as `comparisons.rs` keeps it.
public final class Comparisons {
    public private(set) var calls = 0
    public private(set) var hash = fnvOffset
    var state: UInt32 = 1
    let kind: Substring
    let number: Int

    public init(_ mode: Substring) {
        let parts = mode.split(separator: ":", omittingEmptySubsequences: false)
        kind = parts.first ?? ""
        number = parts.count > 1 ? Int(parts[1]) ?? 0 : 0
        if kind == "random" { state = UInt32(truncatingIfNeeded: number) }
    }

    public func log(_ value: UInt32) {
        hash = (hash ^ value) &* fnvPrime
    }

    public func log(id: Int) {
        log(UInt32(truncatingIfNeeded: id))
    }

    func random() -> UInt32 {
        state ^= state << 13
        state ^= state >> 17
        state ^= state << 5
        return state
    }

    /// One comparison of `left` with `right`, counted and logged, as the mode answers it.
    public func compare(_ left: Element, _ right: Element) throws(Panic) -> Ordering {
        calls += 1
        log(id: left.id)
        log(id: right.id)
        if kind == "random" { return [Ordering.Less, .Equal, .Greater][Int(random() % 3)] }
        if kind == "panic" && calls == number { try Panics.raise(
            "comparator panic", at: Location(file: #fileID, line: #line, column: #column)) }
        return left.key < right.key ? .Less : left.key > right.key ? .Greater : .Equal
    }
}

/// The comparisons of the case being run, which the witnesses below answer with.
nonisolated(unsafe) public var comparisons = Comparisons("")

/// `PartialOrd` of an element: the case's comparisons.
public enum Recorded: PartialOrdWitness {
    public typealias Value = Element
    public typealias Other = Element

    public static func partialCmp(
        _ value: Element, _ other: Element, at location: Location
    ) throws(Panic) -> Ordering? {
        try comparisons.compare(value, other)
    }
}

/// `Ord` of an element: the same comparisons.
public enum RecordedOrd: OrdWitness {
    public typealias Value = Element
    public typealias Comparing = Recorded

    public static func cmp(_ value: Element, _ other: Element) throws(Panic) -> Ordering {
        try comparisons.compare(value, other)
    }
}

/// `PartialEq` of an element: whether the comparisons say the two are equal.
public enum RecordedEq: PartialEqWitness {
    public typealias Value = Element
    public typealias Other = Element

    public static func eq(
        _ value: Element, _ other: Element, at location: Location
    ) throws(Panic) -> Swift.Bool {
        try comparisons.compare(value, other) == .Equal
    }
}

public func joined(_ values: [Int]) -> String {
    values.map(String.init).joined(separator: ",")
}

/// The values themselves where there are few, and their hash where there are many.
public func summary(_ values: [Int]) -> String {
    if values.count <= 300 { return joined(values) }
    var hash = fnvOffset
    for value in values { hash = (hash ^ UInt32(truncatingIfNeeded: value)) &* fnvPrime }
    return "#\(hash)"
}

public func numbers(_ text: Substring) -> [Int] {
    text.isEmpty ? [] : text.split(separator: ",").map { (part: Substring) in Int(part) ?? 0 }
}

/// The text of a panic.
public func panicked(_ panic: Panic) -> String {
    "panic:\(String(decoding: panic.message, as: UTF8.self))"
}

/// Counts the results a replay compares with Rust's, and reports the first few of each kind
/// that disagree.
@MainActor public final class Tally {
    var cases = 0
    var mismatches = 0
    var kinds: [Substring: Int] = [:]

    public init() {}

    public func compare(_ label: String, _ expected: String, _ actual: String) {
        cases += 1
        if expected == actual { return }
        mismatches += 1
        let kind = label.split(separator: " ").first ?? ""
        kinds[kind, default: 0] += 1
        if kinds[kind, default: 0] <= 6 { print("\(label)\n  rust:  \(expected)\n  swift: \(actual)") }
    }

    /// Says how many results agreed, and ends the process, failing where any did not.
    public func finish(_ what: String) -> Never {
        print("\(cases - mismatches) of \(cases) \(what) results agree with Rust's")
        if mismatches > 0 {
            print("\(mismatches) disagree: \(kinds.map { (kind: Substring, count: Int) in "\(kind) \(count)" }.joined(separator: ", "))")
        }
        exit(mismatches == 0 && cases > 0 ? 0 : 1)
    }
}

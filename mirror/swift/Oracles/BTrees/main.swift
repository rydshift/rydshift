// The runtime's `BTreeMap` and `BTreeSet` against Rust's own: every case the native oracle
// (`tooling/oracles/std_oracle`'s `btree_oracle`, on standard input) ran is run again here, and
// each must give the same results, compare the same keys in the same order, drop the same values in
// the same order, end the same way and hold the same keys. Which keys a search compares follows the
// shape of the tree, so a tree that compares as Rust's does has Rust's shape.

#if canImport(Glibc)
    import Glibc
#else
    import Darwin
#endif
import OracleSupport
import RydshiftMirror

StdLocations.set(oracleStdLocationsTable())

/// What a value's drop adds to its id, as `keys.rs` has it.
let valueOffset = 500_000
/// The id of a key a case searches with.
let searchId = 1_000_000

struct Value {
    let id: Int
}

func dropKey(_ key: Element) {
    comparisons.log(keyDrop)
    comparisons.log(id: key.id)
}

func dropValue(_ value: Value) {
    comparisons.log(keyDrop)
    comparisons.log(id: value.id + valueOffset)
}

nonisolated(unsafe) let drops = EntryDrops<Element, Value>(
    key: { (key: Element) throws(Panic) in dropKey(key) }, value: { (value: Value) throws(Panic) in dropValue(value) })
nonisolated(unsafe) let elementDrops = EntryDrops<Element, ()>(key: { (key: Element) throws(Panic) in dropKey(key) }, value: nil)

func search(_ key: Int) -> Element { Element(key: key, id: searchId) }

func pairsOf(_ text: Substring) -> [(Int, Int)] {
    if text.isEmpty { return [] }
    return text.split(separator: ";").map { (pair: Substring) in
        let parts = pair.split(separator: ":").map { (part: Substring) in Int(part) ?? 0 }
        return (parts.first ?? 0, parts.count > 1 ? parts[1] : 0)
    }
}

/// A range's ends, as `start:end` or `start:=end`, either end left out where it is unbounded.
func rangeOf(_ text: Substring) -> (Bound<Element>, Bound<Element>) {
    let parts = text.split(separator: ":", omittingEmptySubsequences: false)
    let start = parts.first ?? ""
    let end = parts.count > 1 ? parts[1] : ""
    let inclusive = end.hasPrefix("=")
    let last = inclusive ? end.dropFirst() : end
    let lower: Bound<Element> = start.isEmpty ? .Unbounded : .Included(search(Int(start) ?? 0))
    let upper: Bound<Element> =
        last.isEmpty ? .Unbounded : inclusive ? .Included(search(Int(last) ?? 0)) : .Excluded(search(Int(last) ?? 0))
    return (lower, upper)
}

nonisolated(unsafe) var mapLayout = SortLayout(size: 0, copy: false, freeze: true)
nonisolated(unsafe) var setLayout = SortLayout(size: 0, copy: false, freeze: true)

func ids<Item>(_ items: Iter<Item>, _ element: (Item) -> Element) throws(Panic) -> [Int] {
    var found: [Int] = []
    while let item = try items.next() { found.append(element(item).id) }
    return found
}

/// Runs one operation of a map case, as `maps.rs` runs it, and says what it gave.
func mapOperation(_ map: inout BTreeMap<Element, Value>, _ label: Substring) throws(Panic) -> String {
    let code = label.first ?? " "
    let rest = label.dropFirst()
    let parts = rest.split(separator: ":", omittingEmptySubsequences: false)
    let first = Int(parts.first ?? "") ?? 0
    let second = parts.count > 1 ? Int(parts[1]) ?? 0 : 0
    func found(_ value: Value?) -> String {
        guard let value else { return "-" }
        dropValue(value)
        return String(value.id)
    }
    switch code {
    case "i": return found(try map.insert(Element(key: first, id: second), Value(id: second)))
    case "r": return found(try map.remove(search(first)))
    case "g": return (try map.get(search(first))).map { (value: Value) in String(value.id) } ?? "-"
    case "c": return String(try map.containsKey(search(first)))
    case "e":
        let entry = try map.entry(Element(key: first, id: second))
        return String(try entry.orInsertWith { () throws(Panic) in Value(id: second) }.value.id)
    case "R":
        let (lower, upper) = rangeOf(rest)
        return summary(try ids(try map.range(
            lower, upper, Recorded.self, RecordedEq.self, RecordedOrd.self, Itself<Element>.self
        )) { (pair: (Element, Value)) in pair.0 })
    case "s":
        let split = try map.splitOff(search(first))
        let found = try ids(split.iter()) { (pair: (Element, Value)) in pair.0 }
        try split.clear()
        return summary(found)
    case "a":
        let other = BTreeMap<Element, Value>.new(RecordedOrd.self, drops)
        let built = pairsOf(rest).map { (pair: (Int, Int)) in (Element(key: pair.0, id: pair.1), Value(id: pair.1)) }
        do throws(Panic) {
            for (index, (key, value)) in built.enumerated() {
                do {
                    if let old = try other.insert(key, value) { dropValue(old) }
                } catch let panic {
                    Panics.unwinding(panic) { () throws(Panic) in
                        for (key, value) in built.dropFirst(index + 1) {
                            try Panics.withCleanup({ () throws(Panic) in dropKey(key) }, { () throws(Panic) in dropValue(value) })
                        }
                    }
                    throw panic
                }
            }
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try other.clear() }
            throw panic
        }
        try map.append(other)
        return String(map.len)
    case "k":
        try map.retain { (key: Element, _: MutRef<Value>) throws(Panic) in
            comparisons.log(keyCall)
            comparisons.log(id: key.id)
            return key.id % first != 0
        }
        return String(map.len)
    case "p", "q":
        guard let popped = code == "p" ? map.popFirst() : map.popLast() else { return "-" }
        let (key, value) = popped
        dropKey(key)
        dropValue(value)
        return String(key.id)
    case "f":
        let built = pairsOf(rest).map { (pair: (Int, Int)) in (Element(key: pair.0, id: pair.1), Value(id: pair.1)) }
        let made = try BTreeMap<Element, Value>.gathered(Elements(built, .sequential), RecordedOrd.self, RecordedEq.self, mapLayout, drops)
        try map.clear()
        map = made
        return String(made.len)
    case "l":
        let cloned = try BTreeMap<Element, Value>.Clone<Copied<Element>, Copied<Value>>.clone(map, at: Location(file: #fileID, line: #line, column: #column))
        try map.clear()
        map = cloned
        return String(cloned.len)
    case "x":
        try map.clear()
        return "0"
    default:
        print("no map operation \(label)")
        exit(1)
    }
}

/// A set of the elements `text` lists, gathered as `FromIterator` gathers them.
func gathered(_ text: Substring) throws(Panic) -> BTreeSet<Element> {
    let elements = pairsOf(text).map { (pair: (Int, Int)) in Element(key: pair.0, id: pair.1) }
    return try BTreeSet.gathered(Elements(elements, .sequential), RecordedOrd.self, RecordedEq.self, setLayout, elementDrops)
}

func setOperation(_ set: inout BTreeSet<Element>, _ label: Substring) throws(Panic) -> String {
    let code = label.first ?? " "
    let rest = label.dropFirst()
    let parts = rest.split(separator: ":", omittingEmptySubsequences: false)
    let first = Int(parts.first ?? "") ?? 0
    let second = parts.count > 1 ? Int(parts[1]) ?? 0 : 0
    func listed(_ items: Iter<Element>) throws(Panic) -> String {
        summary(try ids(items) { (element: Element) in element })
    }
    switch code {
    case "i": return String(try set.insert(Element(key: first, id: second)))
    case "r": return String(try set.remove(search(first)))
    case "c": return String(try set.contains(search(first)))
    case "u", "n", "d", "y", "b", "p", "j", "=":
        let other = try gathered(rest)
        let held = set
        return try Panics.withCleanup({ () throws(Panic) -> String in
            switch code {
            case "u": return try listed(held.union(other))
            case "n": return try listed(try held.intersection(other))
            case "d": return try listed(try held.difference(other))
            case "y": return try listed(held.symmetricDifference(other))
            case "b": return String(try held.isSubset(other))
            case "p": return String(try held.isSuperset(other))
            case "j": return String(try held.isDisjoint(other))
            default:
                return String(try BTreeSet<Element>.PartialEq<RecordedEq>.eq(
                    held, other, at: Location(file: #fileID, line: #line, column: #column)))
            }
        }, { () throws(Panic) in try other.clear() })
    case "R":
        let (lower, upper) = rangeOf("\(first):=\(second)")
        return try listed(try set.range(
            lower, upper, Recorded.self, RecordedEq.self, RecordedOrd.self, Itself<Element>.self))
    case "s":
        let split = try set.splitOff(search(first))
        let answer = try listed(split.iter())
        try split.clear()
        return answer
    case "a":
        let other = try gathered(rest)
        let held = set
        try Panics.withCleanup({ () throws(Panic) in try held.append(other) }, { () throws(Panic) in try other.clear() })
        return String(set.len)
    case "k":
        try set.retain { (element: Element) throws(Panic) in
            comparisons.log(keyCall)
            comparisons.log(id: element.id)
            return element.id % first != 0
        }
        return String(set.len)
    case "P":
        guard let popped = set.popFirst() else { return "-" }
        dropKey(popped)
        return String(popped.id)
    case "f":
        let made = try gathered(rest)
        try set.clear()
        set = made
        return String(made.len)
    default:
        print("no set operation \(label)")
        exit(1)
    }
}

/// Runs a case's operations until one panics, then drops what is held, as `run` does.
func runCase(_ kind: Substring, _ mode: Substring, _ labels: [Substring]) -> String {
    comparisons = Comparisons(mode)
    var given: [String] = []
    var outcome = "ok"
    var held: [Int] = []
    do {
        if kind == "map" {
            var map = BTreeMap<Element, Value>.new(RecordedOrd.self, drops)
            for label in labels {
                do {
                    given.append(try mapOperation(&map, label))
                } catch let panic {
                    outcome = panicked(panic)
                    break
                }
            }
            held = try ids(map.iter()) { (pair: (Element, Value)) in pair.0 }
            try map.clear()
        } else {
            var set = BTreeSet<Element>.new(RecordedOrd.self, elementDrops)
            for label in labels {
                do {
                    given.append(try setOperation(&set, label))
                } catch let panic {
                    outcome = panicked(panic)
                    break
                }
            }
            held = try ids(set.iter()) { (element: Element) in element }
            try set.clear()
        }
    } catch let panic {
        outcome = panicked(panic)
    }
    return "\(given.joined(separator: ","))|\(comparisons.calls)|\(comparisons.hash)|\(held.map(String.init).joined(separator: ","))|\(outcome)"
}

let tally = Tally()
var cases = 0
while let line = readLine() {
    if line.isEmpty { continue }
    let fields = line.split(separator: "|", omittingEmptySubsequences: false)
    let kind = fields.first ?? ""
    let mode = fields.count > 1 ? fields[1] : ""
    let operations = fields.count > 2 ? fields[2] : ""
    if kind == "layout" {
        mapLayout = SortLayout(size: Int(mode) ?? 0, copy: false, freeze: true)
        setLayout = SortLayout(size: Int(operations) ?? 0, copy: false, freeze: true)
        continue
    }
    cases += 1
    let labels = operations.isEmpty ? [] : operations.split(separator: ",")
    tally.compare("\(kind) \(mode) case#\(cases)", fields.dropFirst(3).joined(separator: "|"), runCase(kind, mode, labels))
}
tally.finish("B-tree")

// The runtime's sorts, selection and binary heap against Rust's own: every case the native oracle
// (`tooling/oracles/std_oracle`'s `sort_oracle`, on standard input) ran is run again here, and each
// must compare the same elements in the same order, end the same way, and leave every element where
// Rust left it.

#if canImport(Glibc)
    import Glibc
#else
    import Darwin
#endif
import OracleSupport
import RydshiftMirror

// The runtime reads where the standard library reports its panics, which an oracle sets.
StdLocations.set(oracleStdLocationsTable())

func field(_ fields: [Substring], _ index: Int) -> Substring {
    index < fields.count ? fields[index] : ""
}

func ended(_ run: () throws(Panic) -> String) -> String {
    do {
        return try run()
    } catch let panic {
        return panicked(panic)
    }
}

func sortCase(_ fields: [Substring], _ sets: [[Int]]) -> String {
    let set = Int(field(fields, 1)) ?? 0
    let keys = set < sets.count ? sets[set] : []
    let layout = SortLayout(size: Int(field(fields, 3)) ?? 0, copy: field(fields, 4) == "true", freeze: field(fields, 5) == "true")
    var values = keys.enumerated().map { (offset: Int, key: Int) in Element(key: key, id: offset) }
    comparisons = Comparisons(field(fields, 7))
    let operation = field(fields, 6).split(separator: ":", omittingEmptySubsequences: false)
    let name = operation.first ?? ""
    let argument = operation.count > 1 ? Int(operation[1]) ?? 0 : 0
    let second = operation.count > 2 ? Int(operation[2]) ?? 0 : 0
    let outcome = ended { () throws(Panic) -> String in
        switch name {
        case "stable":
            try Sorts.sort(&values, Recorded.self, layout)
            return "ok"
        case "unstable":
            try Sorts.sortUnstable(&values, Recorded.self, layout)
            return "ok"
        case "select":
            try Sorts.selectNthUnstable(&values, UInt(argument), Recorded.self, layout)
            return "ok"
        case "is_sorted":
            return String(try Sorts.isSorted(values, Recorded.self))
        case "cached":
            try Sorts.sortByCachedKey(
                &values,
                { (value: Element) throws(Panic) -> Element in
                    comparisons.log(keyCall)
                    comparisons.log(id: value.id)
                    return value
                },
                Recorded.self,
                SortLayout(size: argument, copy: false, freeze: true),
                SortLayout(size: second, copy: false, freeze: true),
                { (key: Element) in
                    comparisons.log(keyDrop)
                    comparisons.log(id: key.id)
                })
            return "ok"
        default:
            print("no operation \(name)")
            exit(1)
        }
    }
    return "\(outcome)\t\(comparisons.calls)\t\(comparisons.hash)\t\(summary(values.map { (value: Element) in value.id }))"
}

func heapCase(_ fields: [Substring]) -> String {
    comparisons = Comparisons(field(fields, 1))
    var nextId = 0
    func made(_ key: Int) -> Element {
        defer { nextId += 1 }
        return Element(key: key, id: nextId)
    }
    let initial = numbers(field(fields, 2).dropFirst("from:".count)).map(made)
    var heap = BinaryHeap<Element>.new(Recorded.self, .unknown)
    func layout() -> String { joined(heap.values.map { (value: Element) in value.id }) }
    func given(_ value: Element?) -> String { value.map { (held: Element) in String(held.id) } ?? "none" }
    var trace: [String] = []
    var outcome = "ok"
    do {
        heap = try BinaryHeap.from(Elements(initial, .sequential), Recorded.self, .unknown)
        trace.append(layout())
        let script = field(fields, 3)
        for step in script.isEmpty ? [] : script.split(separator: " ") {
            let parts = step.split(separator: ":", omittingEmptySubsequences: false)
            let name = parts.first ?? ""
            let argument = parts.count > 1 ? parts[1] : ""
            var result = ""
            switch name {
            case "push": try heap.push(made(Int(argument) ?? 0))
            case "pop": result = given(try heap.pop())
            case "peek": result = given(heap.peek())
            case "retain":
                let rejected = Int(argument) ?? 0
                try heap.retain { (value: Element) throws(Panic) in value.key % 3 != rejected }
            case "extend": try heap.extend(Elements(numbers(argument).map(made), .sequential))
            case "append": try heap.append(try BinaryHeap.from(Elements(numbers(argument).map(made), .sequential), Recorded.self, .unknown))
            case "sorted":
                let taken = heap
                heap = BinaryHeap<Element>.new(Recorded.self, .unknown)
                result = joined(try taken.intoSortedVec().elements.map { (value: Element) in value.id })
            default:
                print("no step \(step)")
                exit(1)
            }
            trace.append("\(result)|\(layout())")
        }
    } catch let panic {
        outcome = "\(panicked(panic))|\(layout())"
    }
    return "\(outcome)\t\(comparisons.calls)\t\(comparisons.hash)\t\(trace.joined(separator: ";"))"
}

var sets: [[Int]] = []
let tally = Tally()

while let line = readLine() {
    if line.isEmpty { continue }
    let fields = line.split(separator: "\t", omittingEmptySubsequences: false)
    switch field(fields, 0) {
    case "keys":
        sets.append(numbers(field(fields, 1)))
    case "sort":
        let label = "\(field(fields, 2)) \(field(fields, 6)) \(field(fields, 7)) keys#\(field(fields, 1))"
        tally.compare(label, fields.dropFirst(8).joined(separator: "\t"), sortCase(fields, sets))
    case "heap":
        let label = "heap \(fields.dropFirst().prefix(3).joined(separator: " "))"
        tally.compare(label, fields.dropFirst(4).joined(separator: "\t"), heapCase(fields))
    default:
        print("the oracle wrote a line of no kind: \(line.prefix(80))")
        exit(1)
    }
}
tally.finish("sort and heap")

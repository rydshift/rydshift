// Replays the cases `vec_oracle` writes of Rust's `Vec`: each case's operations on the runtime's
// vector, of elements of the case's size and alignment, must leave the capacity Rust's left after
// each. What capacity a vector has follows from the operations and its elements' layout alone, so
// the replay holds integers in place of the elements.

#if canImport(Glibc)
    import Glibc
#else
    import Darwin
#endif
import OracleSupport
import RydshiftMirror

StdLocations.set(oracleStdLocationsTable())
let here = oraclePanicLocation

/// `count` placeholder elements.
func placed(_ count: Int) -> Elements<Int> {
    Elements(Array(repeating: 0, count: count), .sequential)
}

/// `count` items no `TrustedLen` iterator gives, whose hint's lower bound is what is left of the
/// first `lower`: `(0..first).chain((first..count).filter(..))`.
func hinted(_ count: Int, _ lower: Int) -> Iter<Int> {
    let first = min(lower, count)
    return placed(first).chain(placed(count - first).filter { (_: Int) in true })
}

func number(_ text: Substring) -> Int {
    guard let value = Int(text) else {
        print("not a number: \(text)")
        exit(1)
    }
    return value
}

/// The capacities after each of `steps`, from an empty vector of elements of `growth`.
func replayed(_ steps: [Substring], _ growth: VecGrowth) throws(Panic) -> [String] {
    var vector = Vec<Int>(growth: growth)
    var caps: [String] = []
    for step in steps {
        let parts = step.split(separator: ":")
        guard let name = parts.first else { continue }
        let first = parts.count > 1 ? number(parts[1]) : 0
        let second = parts.count > 2 ? number(parts[2]) : 0
        switch name {
        case "with": vector = try Vec<Int>.withCapacity(UInt(first), growth)
        case "push": try vector.push(0)
        case "pop": _ = vector.pop()
        case "insert": try vector.insert(0, 0, at: here)
        case "reserve": try vector.reserve(UInt(first))
        case "exact": try vector.reserveExact(UInt(first))
        case "fit": vector.shrinkToFit()
        case "shrink": vector.shrinkTo(UInt(first))
        case "truncate": vector.truncate(UInt(first))
        case "clear": vector.clear()
        case "extend": try vector.extend(placed(first))
        case "filtered": try vector.extend(placed(first).filter { (_: Int) in true })
        case "hinted": try vector.extend(hinted(first, second))
        case "split":
            let other = try vector.splitOff(UInt(first), at: here)
            caps.append("\(vector.capacity)/\(other.capacity)")
            continue
        case "append": try vector.append(try placed(first).collectVec(growth))
        case "resize": try vector.resize(UInt(first), 0, Copied<Int>.self)
        case "clone": vector = try Vec<Int>.Clone<Copied<Int>>.clone(vector, at: here)
        case "collect": vector = try placed(first).collectVec(growth)
        case "collectfiltered": vector = try placed(first).filter { (_: Int) in true }.collectVec(growth)
        case "collecthinted": vector = try hinted(first, second).collectVec(growth)
        case "back":
            let iterator = vector.intoIter(.sequential)
            for _ in 0..<first { _ = try iterator.next() }
            vector = try iterator.collectVec(growth)
        case "elem": vector = try Vec<Int>.fromElem(0, UInt(first), Copied<Int>.self, growth)
        default:
            print("no step \(step)")
            exit(1)
        }
        caps.append("\(vector.capacity)")
    }
    return caps
}

/// The capacities before and after a vector of `capacity` with `pushed` elements of `source`,
/// given up after `advanced`, is collected mapped to elements of `mapped`.
func remapped(_ source: VecGrowth, _ mapped: VecGrowth, _ capacity: Int, _ pushed: Int, _ advanced: Int)
    throws(Panic) -> String
{
    let vector = try Vec<Int>.withCapacity(UInt(capacity), source)
    try vector.extend(placed(pushed))
    let before = vector.capacity
    let iterator = vector.intoIter(.sequential)
    for _ in 0..<advanced { _ = try iterator.next() }
    let collected = try iterator.map { (_: Int) in 0 }.collectVec(mapped)
    return "\(before) \(collected.capacity)"
}

func growth(_ size: Substring, _ align: Substring) -> VecGrowth {
    VecGrowth(size: number(size), align: number(align))
}

var cases = 0
var failures = 0
while let line = readLine() {
    let fields = line.split(separator: "|", omittingEmptySubsequences: false)
    guard fields.count == 3 else {
        print("a line the oracle does not write: \(line)")
        exit(1)
    }
    let head = fields[0].split(separator: " ")
    let wanted = String(fields[2])
    let got: String
    do throws(Panic) {
        if head.first == "mapped", head.count == 5 {
            let shape = fields[1].split(separator: " ").map(number)
            got = try remapped(growth(head[1], head[2]), growth(head[3], head[4]), shape[0], shape[1], shape[2])
        } else if head.count == 2 {
            got = try replayed(fields[1].split(separator: " "), growth(head[0], head[1])).joined(separator: " ")
        } else {
            print("a case the replay does not read: \(line)")
            exit(1)
        }
    } catch {
        got = "panicked: \(String(decoding: error.message, as: UTF8.self))"
    }
    cases += 1
    if got != wanted {
        failures += 1
        print("\(fields[0])|\(fields[1])\n  Rust:    \(wanted)\n  runtime: \(got)")
    }
}
print("\(cases - failures) of \(cases) vector cases as Rust's")
exit(failures == 0 ? 0 : 1)

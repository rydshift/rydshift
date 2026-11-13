// Replays the cases `deque_oracle` writes of Rust's `VecDeque`: each case's operations on the
// runtime's deque, of elements of the case's size and alignment, must leave Rust's capacity after
// each and wrap where Rust's ring does, its two slices as long as Rust's. Where a deque wraps
// follows from the operations and its elements' layout alone, so the replay holds integers in
// place of the elements.

#if canImport(Glibc)
    import Glibc
#else
    import Darwin
#endif
import OracleSupport
import RydshiftMirror

StdLocations.set(oracleStdLocationsTable())

/// `count` placeholder elements, as a `TrustedLen` iterator gives them.
func placed(_ count: Int) -> Elements<Int> {
    Elements(Array(repeating: 0, count: count), .sequential)
}

func number(_ text: Substring) -> Int {
    guard let value = Int(text) else {
        print("not a number: \(text)")
        exit(1)
    }
    return value
}

func shape(_ deque: VecDeque<Int>) -> String {
    let (front, back) = deque.asSlices()
    return "\(deque.capacity)/\(front.count)/\(back.count)"
}

/// The layouts after each of `steps`, from an empty deque of elements of `growth`.
func replayed(_ steps: [Substring], _ growth: VecGrowth) throws(Panic) -> [String] {
    var deque = VecDeque<Int>(growth: growth)
    var shapes: [String] = []
    for step in steps {
        let parts = step.split(separator: ":")
        guard let name = parts.first else { continue }
        let first = parts.count > 1 ? number(parts[1]) : 0
        let second = parts.count > 2 ? number(parts[2]) : 0
        switch name {
        case "with": deque = try VecDeque<Int>.withCapacity(UInt(first), growth)
        case "pushb": try deque.pushBack(0)
        case "pushf": try deque.pushFront(0)
        case "popb": _ = deque.popBack()
        case "popf": _ = deque.popFront()
        case "insert": try deque.insert(UInt(first), 0)
        case "remove": _ = deque.remove(UInt(first))
        case "swapb": _ = deque.swapRemoveBack(UInt(first))
        case "swapf": _ = deque.swapRemoveFront(UInt(first))
        case "reserve": try deque.reserve(UInt(first))
        case "exact": try deque.reserveExact(UInt(first))
        case "fit": deque.shrinkToFit()
        case "shrink": deque.shrinkTo(UInt(first))
        case "truncate": try deque.truncate(UInt(first))
        case "clear": try deque.clear()
        case "extend": try deque.extend(placed(first))
        case "filtered": try deque.extend(placed(first).filter { (_: Int) in true })
        case "contig": _ = deque.makeContiguous()
        case "rotl": try deque.rotateLeft(UInt(first))
        case "rotr": try deque.rotateRight(UInt(first))
        case "split":
            let other = try deque.splitOff(UInt(first))
            shapes.append("\(shape(deque));\(shape(other))")
            continue
        case "append": try deque.append(try VecDeque<Int>.gathered(placed(first), growth))
        case "resize": try deque.resize(UInt(first), 0, Copied<Int>.self)
        case "retain":
            var position = 0
            try deque.retain { (_: Int) in
                defer { position += 1 }
                return position % 2 == 0
            }
        case "clone":
            deque = try VecDeque<Int>.Clone<Copied<Int>, NoGlue<Int>>.clone(deque, at: oraclePanicLocation)
        // The drain dropped as Rust's `drop` of it: what it holds dropped, then the parts joined.
        case "drain": try deque.drain(RustRange(UInt(first), UInt(second))).drop()
        case "fromvec":
            let vector = try Vec<Int>.withCapacity(UInt(first), growth)
            try vector.extend(placed(second))
            deque = try VecDeque<Int>.gathered(vector.intoIter(.sequential), growth)
        case "collect": deque = try VecDeque<Int>.gathered(placed(first), growth)
        case "back":
            let iterator = deque.intoIter()
            for _ in 0..<first { _ = try iterator.next() }
            deque = try VecDeque<Int>.gathered(iterator, growth)
        default:
            print("no step \(step)")
            exit(1)
        }
        shapes.append(shape(deque))
    }
    return shapes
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
    guard head.count == 2 else {
        print("a case the replay does not read: \(line)")
        exit(1)
    }
    let wanted = String(fields[2])
    let got: String
    do throws(Panic) {
        got = try replayed(fields[1].split(separator: " "), VecGrowth(size: number(head[0]), align: number(head[1])))
            .joined(separator: " ")
    } catch {
        got = "panicked: \(String(decoding: error.message, as: UTF8.self))"
    }
    cases += 1
    if got != wanted {
        failures += 1
        print("\(fields[0])|\(fields[1])\n  Rust:    \(wanted)\n  runtime: \(got)")
    }
}
print("\(cases - failures) of \(cases) deque cases as Rust's")
exit(failures == 0 ? 0 : 1)

// What Rust's stable and unstable sorts share (`core::slice::sort::shared`): runs, pivots and
// the small sorts. Every function works on `values` from `start`, its positions absolute, so a
// comparison that panics leaves the slice exactly as Rust's guards leave it.

/// A comparison as Rust's sorts take it: whether the first orders before the second.
typealias IsLess<Element> = (Element, Element) throws(Panic) -> Swift.Bool

func copyElements<Element>(
    _ source: [Element], _ from: Swift.Int, _ target: inout [Element], _ to: Swift.Int, _ count: Swift.Int
) {
    for offset in 0..<count { target[to + offset] = source[from + offset] }
}

func reverseElements<Element>(_ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int) {
    var left = start
    var right = start + length - 1
    while left < right {
        values.swapAt(left, right)
        left += 1
        right -= 1
    }
}

/// `(length | 1).ilog2()`.
func lengthLog2(_ length: Swift.Int) -> Swift.Int {
    Swift.Int.bitWidth - 1 - (length | 1).leadingZeroBitCount
}

func panicOnOrdViolation() throws(Panic) -> Never {
    try Panics.raise(
        "user-provided comparison function does not correctly implement a total order",
        at: StdLocations.current.slices.sortOrderViolation)
}

/// `insert_tail`: sorts `begin...tail`, of which `begin..<tail` is sorted.
func insertTail<Element>(
    _ values: inout [Element], _ begin: Swift.Int, _ tail: Swift.Int, _ isLess: IsLess<Element>
) throws(Panic) {
    var sift = tail - 1
    if !(try isLess(values[tail], values[sift])) { return }
    let held = values[tail]
    var gap = tail
    defer { values[gap] = held }
    while true {
        values[gap] = values[sift]
        gap = sift
        if sift == begin { break }
        sift -= 1
        if !(try isLess(held, values[sift])) { break }
    }
}

/// `insertion_sort_shift_left`: sorts the `length` elements, the first `offset` sorted.
func insertionSortShiftLeft<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int, _ offset: Swift.Int, _ isLess: IsLess<Element>
) throws(Panic) {
    precondition(offset != 0 && offset <= length, "an insertion sort past its slice")
    var tail = start + offset
    while tail != start + length {
        try insertTail(&values, start, tail, isLess)
        tail += 1
    }
}

/// `find_existing_run`: how long the sorted run at the start is, and whether it descends.
func findExistingRun<Element>(
    _ values: [Element], _ start: Swift.Int, _ length: Swift.Int, _ isLess: IsLess<Element>
) throws(Panic) -> (Swift.Int, Swift.Bool) {
    if length < 2 { return (length, false) }
    var runLength = 2
    let descending = try isLess(values[start + 1], values[start])
    if descending {
        while runLength < length, try isLess(values[start + runLength], values[start + runLength - 1]) {
            runLength += 1
        }
    } else {
        while runLength < length, !(try isLess(values[start + runLength], values[start + runLength - 1])) {
            runLength += 1
        }
    }
    return (runLength, descending)
}

let pseudoMedianRecThreshold = 64

/// `choose_pivot`: the position, from `start`, of a pseudomedian of the slice.
func choosePivot<Element>(
    _ values: [Element], _ start: Swift.Int, _ length: Swift.Int, _ isLess: IsLess<Element>
) throws(Panic) -> Swift.Int {
    precondition(length >= 8, "a pivot chosen from fewer than eight elements")
    let eighth = length / 8
    let first = start
    let middle = start + eighth * 4
    let last = start + eighth * 7
    if length < pseudoMedianRecThreshold {
        return try median3(values, first, middle, last, isLess) - start
    }
    return try median3Rec(values, first, middle, last, eighth, isLess) - start
}

func median3Rec<Element>(
    _ values: [Element], _ first: Swift.Int, _ middle: Swift.Int, _ last: Swift.Int, _ count: Swift.Int,
    _ isLess: IsLess<Element>
) throws(Panic) -> Swift.Int {
    if count * 8 < pseudoMedianRecThreshold { return try median3(values, first, middle, last, isLess) }
    let eighth = count / 8
    return try median3(
        values,
        try median3Rec(values, first, first + eighth * 4, first + eighth * 7, eighth, isLess),
        try median3Rec(values, middle, middle + eighth * 4, middle + eighth * 7, eighth, isLess),
        try median3Rec(values, last, last + eighth * 4, last + eighth * 7, eighth, isLess),
        isLess)
}

func median3<Element>(
    _ values: [Element], _ first: Swift.Int, _ middle: Swift.Int, _ last: Swift.Int, _ isLess: IsLess<Element>
) throws(Panic) -> Swift.Int {
    let firstBelowMiddle = try isLess(values[first], values[middle])
    let firstBelowLast = try isLess(values[first], values[last])
    if firstBelowMiddle == firstBelowLast {
        let middleBelowLast = try isLess(values[middle], values[last])
        return middleBelowLast != firstBelowMiddle ? last : middle
    }
    return first
}

/// `sort4_stable`: the four elements at `from`, sorted into `target` at `to`.
func sort4Stable<Element>(
    _ source: [Element], _ from: Swift.Int, _ target: inout [Element], _ to: Swift.Int, _ isLess: IsLess<Element>
) throws(Panic) {
    // Two ordered pairs, then their least and greatest, then the two left between.
    let firstSwapped = try isLess(source[from + 1], source[from])
    let secondSwapped = try isLess(source[from + 3], source[from + 2])
    let firstLow = from + (firstSwapped ? 1 : 0)
    let firstHigh = from + (firstSwapped ? 0 : 1)
    let secondLow = from + 2 + (secondSwapped ? 1 : 0)
    let secondHigh = from + 2 + (secondSwapped ? 0 : 1)
    let secondLowLeast = try isLess(source[secondLow], source[firstLow])
    let firstHighGreatest = try isLess(source[secondHigh], source[firstHigh])
    let least = secondLowLeast ? secondLow : firstLow
    let greatest = firstHighGreatest ? firstHigh : secondHigh
    let unknownLeft = secondLowLeast ? firstLow : firstHighGreatest ? secondLow : firstHigh
    let unknownRight = firstHighGreatest ? secondHigh : secondLowLeast ? firstHigh : secondLow
    let crossed = try isLess(source[unknownRight], source[unknownLeft])
    let low = crossed ? unknownRight : unknownLeft
    let high = crossed ? unknownLeft : unknownRight
    target[to] = source[least]
    target[to + 1] = source[low]
    target[to + 2] = source[high]
    target[to + 3] = source[greatest]
}

/// `sort8_stable`, through eight places of `scratch` from `scratchFrom`.
func sort8Stable<Element>(
    _ source: [Element], _ from: Swift.Int, _ target: inout [Element], _ to: Swift.Int, _ scratchFrom: Swift.Int,
    _ isLess: IsLess<Element>
) throws(Panic) {
    try sort4Stable(source, from, &target, scratchFrom, isLess)
    try sort4Stable(source, from + 4, &target, scratchFrom + 4, isLess)
    let merging = target
    try bidirectionalMerge(merging, scratchFrom, 8, &target, to, isLess)
}

/// `bidirectional_merge`: merges both sorted halves of `source` from both ends into `target`.
func bidirectionalMerge<Element>(
    _ source: [Element], _ from: Swift.Int, _ length: Swift.Int, _ target: inout [Element], _ to: Swift.Int,
    _ isLess: IsLess<Element>
) throws(Panic) {
    let half = length / 2
    var left = from
    var right = from + half
    var out = to
    var leftBack = from + half - 1
    var rightBack = from + length - 1
    var outBack = to + length - 1
    for _ in 0..<half {
        let upLeft = !(try isLess(source[right], source[left]))
        target[out] = source[upLeft ? left : right]
        right += upLeft ? 0 : 1
        left += upLeft ? 1 : 0
        out += 1
        let downLeft = !(try isLess(source[rightBack], source[leftBack]))
        target[outBack] = source[downLeft ? rightBack : leftBack]
        rightBack -= downLeft ? 1 : 0
        leftBack -= downLeft ? 0 : 1
        outBack -= 1
    }
    let leftEnd = leftBack + 1
    let rightEnd = rightBack + 1
    if length % 2 != 0 {
        let leftRemains = left < leftEnd
        target[out] = source[leftRemains ? left : right]
        left += leftRemains ? 1 : 0
        right += leftRemains ? 0 : 1
    }
    if left != leftEnd || right != rightEnd { try panicOnOrdViolation() }
}

/// `small_sort_general_with_scratch`, which needs sixteen places of `scratch` beyond `length`.
func smallSortGeneral<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int, _ scratch: inout [Element], _ isLess: IsLess<Element>,
    _ layout: SortLayout
) throws(Panic) {
    if length < 2 { return }
    precondition(scratch.count >= length + 16, "a small sort without its scratch")
    let half = length / 2
    let presorted: Swift.Int
    if layout.size <= 16 && length >= 16 {
        try sort8Stable(values, start, &scratch, 0, length, isLess)
        try sort8Stable(values, start + half, &scratch, half, length + 8, isLess)
        presorted = 8
    } else if length >= 8 {
        try sort4Stable(values, start, &scratch, 0, isLess)
        try sort4Stable(values, start + half, &scratch, half, isLess)
        presorted = 4
    } else {
        scratch[0] = values[start]
        scratch[half] = values[start + half]
        presorted = 1
    }
    for offset in [0, half] {
        let desired = offset == 0 ? half : length - half
        var index = presorted
        while index < desired {
            scratch[offset + index] = values[start + offset + index]
            try insertTail(&scratch, offset, offset + index, isLess)
            index += 1
        }
    }
    do {
        try bidirectionalMerge(scratch, 0, length, &values, start, isLess)
    } catch let panic {
        copyElements(scratch, 0, &values, start, length)
        throw panic
    }
}

let network9: [(Swift.Int, Swift.Int)] = [
    (0, 3), (1, 7), (2, 5), (4, 8), (0, 7), (2, 4), (3, 8), (5, 6), (0, 2), (1, 3), (4, 5),
    (7, 8), (1, 4), (3, 6), (5, 7), (0, 1), (2, 4), (3, 5), (6, 8), (2, 3), (4, 5), (6, 7),
    (1, 2), (3, 4), (5, 6),
]

let network13: [(Swift.Int, Swift.Int)] = [
    (0, 12), (1, 10), (2, 9), (3, 7), (5, 11), (6, 8), (1, 6), (2, 3), (4, 11), (7, 9),
    (8, 10), (0, 4), (1, 2), (3, 6), (7, 8), (9, 10), (11, 12), (4, 6), (5, 9), (8, 11),
    (10, 12), (0, 5), (3, 8), (4, 7), (6, 11), (9, 10), (0, 1), (2, 5), (6, 9), (7, 8),
    (10, 11), (1, 3), (2, 4), (5, 6), (9, 10), (1, 2), (3, 4), (5, 7), (6, 8), (2, 3),
    (4, 5), (6, 7), (8, 9), (3, 4), (5, 6),
]

/// `sort9_optimal` and `sort13_optimal`: a sorting network over the region at `start`.
func sortNetwork<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ network: [(Swift.Int, Swift.Int)], _ isLess: IsLess<Element>
) throws(Panic) {
    for (first, second) in network where try isLess(values[start + second], values[start + first]) {
        values.swapAt(start + first, start + second)
    }
}

/// `small_sort_network`, for a `Copy` type of at most eight bytes.
func smallSortNetwork<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int, _ isLess: IsLess<Element>
) throws(Panic) {
    if length < 2 { return }
    precondition(length <= 32, "a network sort of more than thirty-two elements")
    let half = length / 2
    let noMerge = length < 18
    var regionStart = start
    var regionLength = noMerge ? length : half
    while true {
        var presorted = 1
        if regionLength >= 13 {
            try sortNetwork(&values, regionStart, network13, isLess)
            presorted = 13
        } else if regionLength >= 9 {
            try sortNetwork(&values, regionStart, network9, isLess)
            presorted = 9
        }
        try insertionSortShiftLeft(&values, regionStart, regionLength, presorted, isLess)
        if noMerge { return }
        if regionStart != start { break }
        regionStart = start + half
        regionLength = length - half
    }
    var merged = Array(values[start..<(start + length)])
    try bidirectionalMerge(values, start, length, &merged, 0, isLess)
    copyElements(merged, 0, &values, start, length)
}

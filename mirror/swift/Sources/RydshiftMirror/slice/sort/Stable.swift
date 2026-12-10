// Rust's stable sort, driftsort (`core::slice::sort::stable`): runs found or made, merged in
// the order powersort chooses, with a stable quicksort for what has no run of its own.

let maxFullAllocBytes = 8_000_000
let stackScratchBytes = 4096
let minSqrtRunLength = 64

/// A logical run: its length, and whether it is sorted yet.
struct Run {
    let length: Swift.Int
    let sorted: Swift.Bool
}

/// `slice::sort::stable::sort`.
func stableSort<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int, _ isLess: IsLess<Element>, _ layout: SortLayout
) throws(Panic) {
    // Values of a type with no size are all equal.
    if layout.size == 0 || length < 2 { return }
    if length <= alwaysInsertionSortLength {
        try insertionSortShiftLeft(&values, start, length, 1, isLess)
        return
    }
    // The scratch is as long as Rust's: four kilobytes on the stack when that holds what the
    // sort asks for, and otherwise what it asks for.
    let allocation = Swift.max(
        length - length / 2, Swift.min(length, maxFullAllocBytes / layout.size), smallSortGeneralScratchLength)
    let stack = stackScratchBytes / layout.size
    var scratch = [Element](repeating: values[start], count: stack >= allocation ? stack : allocation)
    let eager = length <= SmallSort.stable(layout).threshold * 2
    try driftSort(&values, start, length, &scratch, eager, isLess, layout)
}

/// `drift::sort`: when `eager`, only small sorts and merges.
func driftSort<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int, _ scratch: inout [Element], _ eager: Swift.Bool,
    _ isLess: IsLess<Element>, _ layout: SortLayout
) throws(Panic) {
    if length < 2 { return }
    let scale = mergeTreeScaleFactor(length)
    let minGoodRunLength =
        length <= minSqrtRunLength * minSqrtRunLength
        ? Swift.min(length - length / 2, minSqrtRunLength)
        : sqrtApprox(length)
    var runs: [Run] = []
    var depths: [Swift.Int] = []
    var scan = 0
    var previous = Run(length: 0, sorted: true)
    while true {
        var next = Run(length: 0, sorted: true)
        var desiredDepth = 0
        if scan < length {
            next = try createRun(
                &values, start + scan, length - scan, &scratch, minGoodRunLength, eager, isLess, layout)
            desiredDepth = mergeTreeDepth(scan - previous.length, scan, scan + next.length, scale)
        }
        while runs.count > 1, let left = runs.last, let depth = depths.last, depth >= desiredDepth {
            runs.removeLast()
            depths.removeLast()
            let merged = left.length + previous.length
            previous = try logicalMerge(
                &values, start + scan - merged, merged, &scratch, left, previous, isLess, layout)
        }
        runs.append(previous)
        depths.append(desiredDepth)
        if scan >= length { break }
        scan += next.length
        previous = next
    }
    if !previous.sorted { try stableQuicksort(&values, start, length, &scratch, isLess, layout) }
}

/// `ceil(2^62 / length)`, which rescales a position to the merge tree's number line.
func mergeTreeScaleFactor(_ length: Swift.Int) -> UInt64 {
    let count = UInt64(length)
    return ((1 << 62) + count - 1) / count
}

/// The depth the merge node between `left..<middle` and `middle..<right` wants.
func mergeTreeDepth(_ left: Swift.Int, _ middle: Swift.Int, _ right: Swift.Int, _ scale: UInt64) -> Swift.Int {
    let leftPoint = scale &* UInt64(left + middle)
    let rightPoint = scale &* UInt64(middle + right)
    return (leftPoint ^ rightPoint).leadingZeroBitCount
}

/// `sqrt_approx`: `2^ceil(log2(n) / 2)` refined once by Newton's method.
func sqrtApprox(_ length: Swift.Int) -> Swift.Int {
    let shift = (1 + lengthLog2(length)) / 2
    return ((1 << shift) + (length >> shift)) / 2
}

/// `logical_merge`: two runs merge lazily unless one is sorted or they outgrow the scratch.
func logicalMerge<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int, _ scratch: inout [Element], _ left: Run,
    _ right: Run, _ isLess: IsLess<Element>, _ layout: SortLayout
) throws(Panic) -> Run {
    if length <= scratch.count && !left.sorted && !right.sorted {
        return Run(length: length, sorted: false)
    }
    if !left.sorted { try stableQuicksort(&values, start, left.length, &scratch, isLess, layout) }
    if !right.sorted {
        try stableQuicksort(&values, start + left.length, length - left.length, &scratch, isLess, layout)
    }
    try merge(&values, start, length, &scratch, left.length, isLess)
    return Run(length: length, sorted: true)
}

/// `create_run`: a run already there that is long enough, or one made or left to make.
func createRun<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int, _ scratch: inout [Element],
    _ minGoodRunLength: Swift.Int, _ eager: Swift.Bool, _ isLess: IsLess<Element>, _ layout: SortLayout
) throws(Panic) -> Run {
    if length >= minGoodRunLength {
        let (runLength, descending) = try findExistingRun(values, start, length, isLess)
        if runLength >= minGoodRunLength {
            if descending { reverseElements(&values, start, runLength) }
            return Run(length: runLength, sorted: true)
        }
    }
    if eager {
        let eagerLength = Swift.min(SmallSort.stable(layout).threshold, length)
        try stableQuicksort(&values, start, eagerLength, &scratch, 0, nil, isLess, layout)
        return Run(length: eagerLength, sorted: true)
    }
    return Run(length: Swift.min(minGoodRunLength, length), sorted: false)
}

func stableQuicksort<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int, _ scratch: inout [Element], _ isLess: IsLess<Element>,
    _ layout: SortLayout
) throws(Panic) {
    try stableQuicksort(&values, start, length, &scratch, 2 * lengthLog2(length), nil, isLess, layout)
}

/// `stable::quicksort::quicksort`: past `limit` bad pivots, an eager driftsort.
func stableQuicksort<Element>(
    _ values: inout [Element], _ initialStart: Swift.Int, _ initialLength: Swift.Int, _ scratch: inout [Element],
    _ initialLimit: Swift.Int, _ initialAncestor: Element?, _ isLess: IsLess<Element>, _ layout: SortLayout
) throws(Panic) {
    var start = initialStart
    var length = initialLength
    var limit = initialLimit
    var leftAncestor = initialAncestor
    let small = SmallSort.stable(layout)
    while true {
        if length <= small.threshold {
            switch small {
            case .general: try smallSortGeneral(&values, start, length, &scratch, isLess, layout)
            case .insertion, .network:
                if length >= 2 { try insertionSortShiftLeft(&values, start, length, 1, isLess) }
            }
            return
        }
        if limit == 0 {
            try driftSort(&values, start, length, &scratch, true, isLess, layout)
            return
        }
        limit -= 1
        let pivotPosition = try choosePivot(values, start, length, isLess)
        // A copy of the pivot for the partition to its right is sound only for a `Freeze` type.
        let pivot: Element? = layout.freeze ? values[start + pivotPosition] : nil
        var equalPartition = false
        if let ancestor = leftAncestor { equalPartition = !(try isLess(ancestor, values[start + pivotPosition])) }
        var leftLength = 0
        if !equalPartition {
            leftLength = try stablePartition(&values, start, length, &scratch, pivotPosition, false, isLess)
            equalPartition = leftLength == 0
        }
        if equalPartition {
            let middle = try stablePartition(
                &values, start, length, &scratch, pivotPosition, true,
                { (left: Element, right: Element) throws(Panic) in !(try isLess(right, left)) })
            start += middle
            length -= middle
            leftAncestor = nil
            continue
        }
        try stableQuicksort(&values, start + leftLength, length - leftLength, &scratch, limit, pivot, isLess, layout)
        length = leftLength
    }
}

/// `stable_partition`: the elements less than the pivot, in order, then the rest, in order. It
/// writes into the scratch and leaves the slice untouched until every comparison is made.
func stablePartition<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int, _ scratch: inout [Element],
    _ pivotPosition: Swift.Int, _ pivotGoesLeft: Swift.Bool, _ isLess: IsLess<Element>
) throws(Panic) -> Swift.Int {
    precondition(scratch.count >= length && pivotPosition < length, "a stable partition without its scratch")
    let pivot = values[start + pivotPosition]
    var numLeft = 0
    var back = length
    var scan = 0
    func partitionOne(_ towardsLeft: Swift.Bool) {
        back -= 1
        scratch[(towardsLeft ? 0 : back) + numLeft] = values[start + scan]
        numLeft += towardsLeft ? 1 : 0
        scan += 1
    }
    var loopEnd = pivotPosition
    while true {
        while scan < loopEnd { partitionOne(try isLess(values[start + scan], pivot)) }
        if loopEnd == length { break }
        // The pivot is never compared with itself.
        partitionOne(pivotGoesLeft)
        loopEnd = length
    }
    copyElements(scratch, 0, &values, start, numLeft)
    for index in 0..<(length - numLeft) {
        values[start + numLeft + index] = scratch[length - 1 - index]
    }
    return numLeft
}

/// `merge`: merges the sorted `start..<start + middle` and the rest, the shorter one copied into
/// the scratch. However it ends, what of that copy is left fills the gap it leaves.
func merge<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int, _ scratch: inout [Element], _ middle: Swift.Int,
    _ isLess: IsLess<Element>
) throws(Panic) {
    if middle == 0 || middle >= length || scratch.count < Swift.min(middle, length - middle) { return }
    let leftShorter = middle <= length - middle
    let saved = leftShorter ? start : start + middle
    var savedStart = 0
    var savedEnd = leftShorter ? middle : length - middle
    copyElements(values, saved, &scratch, 0, savedEnd)
    var gap = saved
    defer { copyElements(scratch, savedStart, &values, gap, savedEnd - savedStart) }
    if leftShorter {
        var right = start + middle
        let rightEnd = start + length
        while savedStart != savedEnd && right != rightEnd {
            let takeLeft = !(try isLess(values[right], scratch[savedStart]))
            values[gap] = takeLeft ? scratch[savedStart] : values[right]
            savedStart += takeLeft ? 1 : 0
            right += takeLeft ? 0 : 1
            gap += 1
        }
    } else {
        var out = start + length
        while true {
            let left = gap - 1
            let right = savedEnd - 1
            out -= 1
            let takeLeft = try isLess(scratch[right], values[left])
            values[out] = takeLeft ? values[left] : scratch[right]
            gap = left + (takeLeft ? 0 : 1)
            savedEnd = right + (takeLeft ? 1 : 0)
            if gap == start || savedEnd == 0 { break }
        }
    }
}

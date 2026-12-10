// Rust's unstable sort, ipnsort (`core::slice::sort::unstable`): a quicksort that falls back to
// heapsort, with a partition and a small sort chosen by the element type's layout.

/// `slice::sort::unstable::sort`.
func unstableSort<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int, _ isLess: IsLess<Element>, _ layout: SortLayout
) throws(Panic) {
    if layout.size == 0 || length < 2 { return }
    if length <= alwaysInsertionSortLength {
        try insertionSortShiftLeft(&values, start, length, 1, isLess)
        return
    }
    let (runLength, descending) = try findExistingRun(values, start, length, isLess)
    if runLength == length {
        if descending { reverseElements(&values, start, length) }
        return
    }
    try unstableQuicksort(&values, start, length, nil, 2 * lengthLog2(length), isLess, layout)
}

/// The small sort of the unstable quicksort, for a run no longer than its threshold.
func unstableSmallSortRun<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int, _ isLess: IsLess<Element>, _ layout: SortLayout
) throws(Panic) {
    switch SmallSort.unstable(layout) {
    case .network:
        try smallSortNetwork(&values, start, length, isLess)
    case .general:
        guard length >= 2 else { return }
        var scratch = [Element](repeating: values[start], count: smallSortGeneralScratchLength)
        try smallSortGeneral(&values, start, length, &scratch, isLess, layout)
    case .insertion:
        if length >= 2 { try insertionSortShiftLeft(&values, start, length, 1, isLess) }
    }
}

/// `unstable::quicksort::quicksort`: past `limit` bad pivots, heapsort.
func unstableQuicksort<Element>(
    _ values: inout [Element], _ initialStart: Swift.Int, _ initialLength: Swift.Int, _ initialAncestor: Element?,
    _ initialLimit: Swift.Int, _ isLess: IsLess<Element>, _ layout: SortLayout
) throws(Panic) {
    var start = initialStart
    var length = initialLength
    var ancestor = initialAncestor
    var limit = initialLimit
    let threshold = SmallSort.unstable(layout).threshold
    while true {
        if length <= threshold {
            try unstableSmallSortRun(&values, start, length, isLess, layout)
            return
        }
        if limit == 0 {
            try heapsort(&values, start, length, isLess)
            return
        }
        limit -= 1
        let pivotPosition = try choosePivot(values, start, length, isLess)
        // A pivot equal to its predecessor is the least of what is left: what equals it goes left.
        if let previous = ancestor, !(try isLess(previous, values[start + pivotPosition])) {
            let numLt = try partition(
                &values, start, length, pivotPosition,
                { (left: Element, right: Element) throws(Panic) in !(try isLess(right, left)) }, layout)
            start += numLt + 1
            length -= numLt + 1
            ancestor = nil
            continue
        }
        let numLt = try partition(&values, start, length, pivotPosition, isLess, layout)
        let pivot = values[start + numLt]
        try unstableQuicksort(&values, start, numLt, ancestor, limit, isLess, layout)
        start += numLt + 1
        length -= numLt + 1
        ancestor = pivot
    }
}

/// `partition`: the elements less than the one at `pivotPosition` to its left, the rest to its
/// right, and the count of the first.
func partition<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int, _ pivotPosition: Swift.Int,
    _ isLess: IsLess<Element>, _ layout: SortLayout
) throws(Panic) -> Swift.Int {
    if length == 0 { return 0 }
    precondition(pivotPosition < length, "a partition around no element")
    values.swapAt(start, start + pivotPosition)
    let pivot = values[start]
    let numLt: Swift.Int
    if partitionsBranchless(layout) {
        numLt = try partitionLomuto(&values, start + 1, length - 1, pivot, isLess)
    } else {
        numLt = try partitionHoare(&values, start + 1, length - 1, pivot, isLess)
    }
    precondition(numLt < length, "a partition counted past its slice")
    values.swapAt(start, start + numLt)
    return numLt
}

/// `partition_lomuto_branchless_cyclic`: the first element is held out, leaving a gap that each
/// step moves to the element it looked at, and that the held element fills at the end, or when a
/// comparison panics.
func partitionLomuto<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int, _ pivot: Element, _ isLess: IsLess<Element>
) throws(Panic) -> Swift.Int {
    if length == 0 { return 0 }
    let held = values[start]
    var numLt = 0
    var gap = start
    do {
        for right in 1..<length {
            let looked = values[start + right]
            let rightIsLt = try isLess(looked, pivot)
            let left = start + numLt
            values[gap] = values[left]
            values[left] = looked
            gap = start + right
            numLt += rightIsLt ? 1 : 0
        }
        let isLessHeld = try isLess(held, pivot)
        let left = start + numLt
        values[gap] = values[left]
        values[left] = held
        numLt += isLessHeld ? 1 : 0
    } catch let panic {
        values[gap] = held
        throw panic
    }
    return numLt
}

/// `partition_hoare_branchy_cyclic`, for types over 96 bytes.
func partitionHoare<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int, _ pivot: Element, _ isLess: IsLess<Element>
) throws(Panic) -> Swift.Int {
    if length == 0 { return 0 }
    var left = start
    var right = start + length
    var gap: (position: Swift.Int, value: Element)? = nil
    defer { if let gap { values[gap.position] = gap.value } }
    while true {
        while left < right, try isLess(values[left], pivot) { left += 1 }
        while true {
            right -= 1
            if left >= right { break }
            if try isLess(values[right], pivot) { break }
        }
        if left >= right { break }
        if let open = gap {
            values[open.position] = values[left]
            gap = (right, open.value)
        } else {
            gap = (right, values[left])
        }
        values[left] = values[right]
        left += 1
    }
    return left - start
}

/// `heapsort`, which never compares an element with one it has not looked at.
func heapsort<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int, _ isLess: IsLess<Element>
) throws(Panic) {
    var index = length + length / 2 - 1
    while index >= 0 {
        var sift = index - length
        if index < length {
            values.swapAt(start, start + index)
            sift = 0
        }
        try siftDown(&values, start, Swift.min(index, length), sift, isLess)
        index -= 1
    }
}

func siftDown<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int, _ initialNode: Swift.Int, _ isLess: IsLess<Element>
) throws(Panic) {
    var node = initialNode
    while true {
        var child = 2 * node + 1
        if child >= length { return }
        if child + 1 < length, try isLess(values[start + child], values[start + child + 1]) { child += 1 }
        if !(try isLess(values[start + node], values[start + child])) { return }
        values.swapAt(start + node, start + child)
        node = child
    }
}

// Rust's selection (`core::slice::sort::select`): the element that belongs at an index, put
// there, with the lesser ones before it and the greater after.

let selectInsertionSortThreshold = 16

/// `partition_at_index`, which checks the index where Rust's does, inside the library.
func partitionAtIndex<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int, _ index: Swift.Int, _ isLess: IsLess<Element>,
    _ layout: SortLayout
) throws(Panic) {
    if index >= length {
        try Panics.raise(
            "partition_at_index index \(index) greater than length of slice \(length)",
            at: StdLocations.current.slices.selectNthUnstableIndex)
    }
    if layout.size == 0 { return }
    if index == length - 1 {
        let found = try maxIndex(values, start, length, isLess)
        values.swapAt(start + found, start + index)
    } else if index == 0 {
        let found = try minIndex(values, start, length, isLess)
        values.swapAt(start + found, start + index)
    } else {
        try partitionAtIndexLoop(&values, start, length, index, isLess, layout)
    }
}

func partitionAtIndexLoop<Element>(
    _ values: inout [Element], _ initialStart: Swift.Int, _ initialLength: Swift.Int, _ initialIndex: Swift.Int,
    _ isLess: IsLess<Element>, _ layout: SortLayout
) throws(Panic) {
    var start = initialStart
    var length = initialLength
    var index = initialIndex
    var ancestor: Element? = nil
    var limit = 16
    while true {
        if length <= selectInsertionSortThreshold {
            if length >= 2 { try insertionSortShiftLeft(&values, start, length, 1, isLess) }
            return
        }
        if limit == 0 {
            try medianOfMedians(&values, start, length, index, isLess, layout)
            return
        }
        limit -= 1
        let pivotPosition = try choosePivot(values, start, length, isLess)
        if let previous = ancestor, !(try isLess(previous, values[start + pivotPosition])) {
            let middle =
                try partition(
                    &values, start, length, pivotPosition,
                    { (left: Element, right: Element) throws(Panic) in !(try isLess(right, left)) }, layout) + 1
            if middle > index { return }
            start += middle
            length -= middle
            index -= middle
            ancestor = nil
            continue
        }
        let middle = try partition(&values, start, length, pivotPosition, isLess, layout)
        if middle < index {
            ancestor = values[start + middle]
            start += middle + 1
            length -= middle + 1
            index -= middle + 1
        } else if middle > index {
            length = middle
        } else {
            return
        }
    }
}

/// The position of the first least element, as `reduce` finds it.
func minIndex<Element>(_ values: [Element], _ start: Swift.Int, _ length: Swift.Int, _ isLess: IsLess<Element>) throws(Panic)
    -> Swift.Int
{
    var found = 0
    for index in 1..<length where try isLess(values[start + index], values[start + found]) { found = index }
    return found
}

/// The position of the last greatest element, as `reduce` finds it.
func maxIndex<Element>(_ values: [Element], _ start: Swift.Int, _ length: Swift.Int, _ isLess: IsLess<Element>) throws(Panic)
    -> Swift.Int
{
    var found = 0
    for index in 1..<length where try isLess(values[start + found], values[start + index]) { found = index }
    return found
}

func medianOfMedians<Element>(
    _ values: inout [Element], _ initialStart: Swift.Int, _ initialLength: Swift.Int, _ initialIndex: Swift.Int,
    _ isLess: IsLess<Element>, _ layout: SortLayout
) throws(Panic) {
    var start = initialStart
    var length = initialLength
    var index = initialIndex
    while true {
        if length <= selectInsertionSortThreshold {
            if length >= 2 { try insertionSortShiftLeft(&values, start, length, 1, isLess) }
            return
        }
        if index == length - 1 {
            let found = try maxIndex(values, start, length, isLess)
            values.swapAt(start + found, start + index)
            return
        }
        if index == 0 {
            let found = try minIndex(values, start, length, isLess)
            values.swapAt(start + found, start + index)
            return
        }
        let middle = try medianOfNinthers(&values, start, length, isLess, layout)
        if middle == index { return }
        if middle > index {
            length = middle
        } else {
            start += middle + 1
            length -= middle + 1
            index -= middle + 1
        }
    }
}

func medianOfNinthers<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ length: Swift.Int, _ isLess: IsLess<Element>, _ layout: SortLayout
) throws(Panic) -> Swift.Int {
    let fraction = length <= 1024 ? length / 12 : length <= 128 * 1024 ? length / 64 : length / 1024
    let pivot = fraction / 2
    let low = length / 2 - pivot
    let high = fraction + low
    let gap = (length - 9 * fraction) / 4
    var before = low - 4 * fraction - gap
    var after = high + gap
    for middle in low..<high {
        try ninther(
            &values, start, isLess,
            [before, middle - fraction, after, before + 1, middle, after + 1, before + 2, middle + fraction, after + 2])
        before += 3
        after += 3
    }
    try medianOfMedians(&values, start + low, fraction, pivot, isLess, layout)
    return try partition(&values, start, length, low + pivot, isLess, layout)
}

/// `ninther`: puts the median of medians of the nine positions at the fifth.
func ninther<Element>(
    _ values: inout [Element], _ start: Swift.Int, _ isLess: IsLess<Element>, _ positions: [Swift.Int]
) throws(Panic) {
    func less(_ left: Swift.Int, _ right: Swift.Int) throws(Panic) -> Swift.Bool {
        try isLess(values[start + left], values[start + right])
    }
    var lowMedian = try medianIndex(less, positions[0], positions[1], positions[2])
    var highMedian = try medianIndex(less, positions[6], positions[7], positions[8])
    if try less(highMedian, lowMedian) { swap(&lowMedian, &highMedian) }
    var low = positions[3]
    var high = positions[5]
    let fifth = positions[4]
    if try less(high, low) { swap(&low, &high) }
    if try less(fifth, low) {
        // The middle median is below the middle trio: the trio's lowest is the candidate.
    } else if try less(high, fifth) {
        low = high
    } else {
        if try less(fifth, lowMedian) {
            values.swapAt(start + fifth, start + lowMedian)
        } else if try less(highMedian, fifth) {
            values.swapAt(start + fifth, start + highMedian)
        }
        return
    }
    if try less(low, lowMedian) {
        low = lowMedian
    } else if try less(highMedian, low) {
        low = highMedian
    }
    values.swapAt(start + low, start + fifth)
}

/// `median_idx`: the position of the median of the three.
func medianIndex(
    _ less: (Swift.Int, Swift.Int) throws(Panic) -> Swift.Bool, _ initialFirst: Swift.Int, _ middle: Swift.Int,
    _ initialLast: Swift.Int
) throws(Panic) -> Swift.Int {
    var first = initialFirst
    var last = initialLast
    if try less(last, first) { swap(&first, &last) }
    if try less(last, middle) { return last }
    if try less(middle, first) { return first }
    return middle
}

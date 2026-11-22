// A range of what the runtime steps, handed to generic code that holds a range as its ends, and
// given back: the same ends, and what stepping an inclusive one left.

extension RustRange {
    /// The range as generic code holds it.
    public func valued() -> ValueRange<T> { ValueRange(start, end) }

    /// The range generic code gives back.
    public convenience init(valued range: ValueRange<T>) {
        self.init(range.start, range.end)
    }

    /// Takes the ends generic code was lent mutably, as it left them.
    public func assignValued(_ range: ValueRange<T>) {
        start = range.start
        end = range.end
    }
}

extension RustRangeInclusive {
    public func valued() -> ValueRangeInclusive<T> {
        var range = ValueRangeInclusive(start, end)
        range.exhausted = exhausted
        return range
    }

    public convenience init(valued range: ValueRangeInclusive<T>) {
        self.init(range.start, range.end)
        exhausted = range.exhausted
    }

    public func assignValued(_ range: ValueRangeInclusive<T>) {
        start = range.start
        end = range.end
        exhausted = range.exhausted
    }
}

extension RustRangeFrom {
    public func valued() -> ValueRangeFrom<T> { ValueRangeFrom(start) }

    /// The range generic code gives back, stepping on as the code it is given back to checks
    /// overflow.
    public convenience init(valued range: ValueRangeFrom<T>, _ checks: OverflowChecks) {
        self.init(range.start, checks)
    }

    public func assignValued(_ range: ValueRangeFrom<T>) {
        start = range.start
    }
}

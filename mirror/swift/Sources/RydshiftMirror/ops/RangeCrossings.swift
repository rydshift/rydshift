// A range of what the runtime steps, handed to generic code that holds a range as its ends, and
// given back: the same ends, and what stepping an inclusive one left.

extension RustRange {
    /// The range as generic code holds it.
    public func valued() -> ValueRange<Subject> { ValueRange(start, end) }

    /// The range generic code gives back.
    public convenience init(valued range: ValueRange<Subject>) {
        self.init(range.start, range.end)
    }

    /// Takes the ends generic code was lent mutably, as it left them.
    public func assignValued(_ range: ValueRange<Subject>) {
        start = range.start
        end = range.end
    }
}

extension RustRangeInclusive {
    public func valued() -> ValueRangeInclusive<Subject> {
        var range = ValueRangeInclusive(start, end)
        range.exhausted = exhausted
        return range
    }

    public convenience init(valued range: ValueRangeInclusive<Subject>) {
        self.init(range.start, range.end)
        exhausted = range.exhausted
    }

    public func assignValued(_ range: ValueRangeInclusive<Subject>) {
        start = range.start
        end = range.end
        exhausted = range.exhausted
    }
}

extension RustRangeFrom {
    public func valued() -> ValueRangeFrom<Subject> { ValueRangeFrom(start) }

    /// The range generic code gives back, stepping on as the code it is given back to checks
    /// overflow.
    public convenience init(valued range: ValueRangeFrom<Subject>, _ checks: OverflowChecks) {
        self.init(range.start, checks)
    }

    public func assignValued(_ range: ValueRangeFrom<Subject>) {
        start = range.start
    }
}

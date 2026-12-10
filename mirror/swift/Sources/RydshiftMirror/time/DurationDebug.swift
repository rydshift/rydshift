extension RustDuration {
    /// In the largest unit it has a whole one of, as Rust's `fmt_decimal` writes it: the
    /// fraction to the precision, a tie rounded to the even digit, the whole padded to the width.
    public enum Debug: DebugWitness {
        public typealias Value = RustDuration

        public static func fmt(_ value: RustDuration, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let prefix: [UInt8] = formatter.signPlus ? [0x2B] : []
            if value.secs > 0 {
                return try decimal(
                    formatter, value.secs, value.nanos, nanosPerSecond / 10, prefix, "s")
            }
            if value.nanos >= nanosPerMilli {
                return try decimal(
                    formatter, UInt64(value.nanos / nanosPerMilli), value.nanos % nanosPerMilli,
                    nanosPerMilli / 10, prefix, "ms")
            }
            if value.nanos >= nanosPerMicro {
                return try decimal(
                    formatter, UInt64(value.nanos / nanosPerMicro), value.nanos % nanosPerMicro,
                    nanosPerMicro / 10, prefix, "µs")
            }
            return try decimal(formatter, UInt64(value.nanos), 0, 1, prefix, "ns")
        }

        /// `integer` and the fraction `fraction / (divisor * 10)`, with `prefix` and `postfix`.
        static func decimal(
            _ formatter: Formatter, _ integer: UInt64, _ fraction: UInt32, _ divisor: UInt32,
            _ prefix: [UInt8], _ postfix: Swift.String
        ) throws(Panic) -> FmtResult {
            var digits = [UInt8](repeating: 0x30, count: 9)
            var position = 0
            var fraction = fraction
            var divisor = divisor
            while fraction > 0 && position < (formatter.precision ?? 9) {
                digits[position] = 0x30 + UInt8(fraction / divisor)
                fraction %= divisor
                divisor /= 10
                position += 1
            }
            // What is left is rounded into the digits written: a tie only where the last is odd.
            var whole: UInt64? = integer
            if fraction > 0 && fraction >= divisor * 5 {
                let tie = fraction == divisor * 5
                let odd = position > 0 ? (digits[position - 1] - 0x30) % 2 == 1 : integer % 2 == 1
                if !tie || odd {
                    var carry = true
                    var back = position
                    while carry && back > 0 {
                        back -= 1
                        if digits[back] < 0x39 {
                            digits[back] += 1
                            carry = false
                        } else {
                            digits[back] = 0x30
                        }
                    }
                    // `nil` is `u64::MAX + 1`.
                    if carry { whole = integer == .max ? nil : integer + 1 }
                }
            }
            let end = formatter.precision.map { value in Swift.min(value, 9) } ?? position
            let shown = formatter.precision ?? position
            let integral = whole.map { value in Array(Swift.String(value).utf8) } ?? Array("18446744073709551616".utf8)
            let unit = Array(postfix.utf8)
            func emit() throws(Panic) -> FmtResult {
                if case .err(let error) = try formatter.written(prefix) { return .err(error) }
                if case .err(let error) = try formatter.written(integral) { return .err(error) }
                if end > 0 {
                    if case .err(let error) = try formatter.written([0x2E]) { return .err(error) }
                    // The digits padded with zeros to the precision, each a write of its own.
                    if case .err(let error) = try formatter.written(digits[..<end]) { return .err(error) }
                    for _ in end..<Swift.max(end, shown) {
                        if case .err(let error) = try formatter.written([0x30]) { return .err(error) }
                    }
                }
                return try formatter.written(unit)
            }
            guard let width = formatter.width else { return try emit() }
            let length =
                prefix.count + postfix.count + integral.count + (end > 0 ? 1 + shown : 0)
            if width <= length { return try emit() }
            let after: Int
            switch try formatter.padding(width - length, .left) {
            case .ok(let count): after = count
            case .err(let error): return .err(error)
            }
            if case .err(let error) = try emit() { return .err(error) }
            return try formatter.fills(after)
        }
    }

    /// `Sum` of durations, as Rust's `sum_durations!` adds them: the seconds, and the
    /// nanoseconds apart, each step that overflows the seconds a panic.
    static func summed(_ next: () throws(Panic) -> RustDuration?) throws(Panic) -> RustDuration {
        let message = Str("sum over duration iterator should not overflow u64::MAX")
        var secs: UInt64 = 0
        var nanos: UInt64 = 0
        while let entry = try next() {
            let (added, overflow) = secs.addingReportingOverflow(entry.secs)
            if overflow { try Panics.raise(displayed: message, at: StdLocations.current.iterators.durationSum) }
            secs = added
            let (more, past) = nanos.addingReportingOverflow(UInt64(entry.nanos))
            if past {
                let (carried, overflow) = secs.addingReportingOverflow(nanos / UInt64(nanosPerSecond))
                if overflow { try Panics.raise(displayed: message, at: StdLocations.current.iterators.durationSum) }
                secs = carried
                nanos = nanos % UInt64(nanosPerSecond) + UInt64(entry.nanos)
            } else {
                nanos = more
            }
        }
        let (carried, overflow) = secs.addingReportingOverflow(nanos / UInt64(nanosPerSecond))
        if overflow { try Panics.raise(displayed: message, at: StdLocations.current.iterators.durationSum) }
        return try new(carried, UInt32(nanos % UInt64(nanosPerSecond)))
    }
}

extension Iter where Item == RustDuration {
    /// `Sum` of the durations it gives, each taken by `next`, as Rust's `for` takes them, which
    /// drops the iterator as it ends or unwinds.
    public func sumDurations() throws(Panic) -> RustDuration {
        try Panics.withCleanup(
            { () throws(Panic) in try RustDuration.summed { () throws(Panic) in try self.next() } },
            { () throws(Panic) in try self.drop() })
    }
}

extension Iter {
    /// `Sum` of options of durations: the sum of a shunt, which ends at the first `None`.
    public func sumDurationsSome() throws(Panic) -> RustDuration? where Item == RustDuration? {
        let shunt = Shunt(self, optionBranch, someOf)
        let total = try shunt.sumDurations()
        return shunt.residual == nil ? total : nil
    }

    /// `Sum` of results of durations, which ends at the first `Err`.
    public func sumDurationsOk<Failure>() throws(Panic) -> RustResult<RustDuration, Failure>
    where Item == RustResult<RustDuration, Failure> {
        let shunt = Shunt(self, resultBranch, okOf)
        let total = try shunt.sumDurations()
        if let failure = shunt.residual { return .err(failure) }
        return .ok(total)
    }
}

extension RustDuration {
    public enum Sum: SumWitness {
        public typealias Value = RustDuration
        public typealias Item = RustDuration

        public static func sum<Iterator, Witness0: IteratorWitness>(_ iterator: Iterator, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> RustDuration where Witness0.Value == Iterator, Witness0.Item == RustDuration
        {
            try SteppedOwning<Witness0>(iterator, Witness0._dropValue).sumDurations()
        }
    }
}

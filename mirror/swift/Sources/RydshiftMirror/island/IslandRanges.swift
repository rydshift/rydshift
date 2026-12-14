// The codecs of ranges, each the ends it has and, where it has both and includes the last, whether
// it ran out, and of what holds one value beside them: a `Bound` is the number of its case, then
// its end, and a `Reverse` what it holds.

extension IslandCodecs {
    /// `start..end` of what the runtime steps: its start, then its end.
    public static func range<Bound: RustStep>(_ bound: IslandCodec<Bound>) -> IslandCodec<RustRange<Bound>> {
        IslandCodec(
            encode: { (value: RustRange<Bound>, writer: inout IslandWriter) throws(Panic) in
                try bound.encode(value.start, &writer)
                try bound.encode(value.end, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> RustRange<Bound> in
                let start = try bound.decode(&reader)
                return RustRange(start, try bound.decode(&reader))
            })
    }

    /// `start..end` of what the runtime does not step, as a range it steps crosses.
    public static func valueRange<Bound>(_ bound: IslandCodec<Bound>) -> IslandCodec<ValueRange<Bound>> {
        IslandCodec(
            encode: { (value: ValueRange<Bound>, writer: inout IslandWriter) throws(Panic) in
                try bound.encode(value.start, &writer)
                try bound.encode(value.end, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> ValueRange<Bound> in
                let start = try bound.decode(&reader)
                return ValueRange(start, try bound.decode(&reader))
            })
    }

    /// `start..=end` of what the runtime steps.
    public static func rangeInclusive<Bound: RustStep>(_ bound: IslandCodec<Bound>) -> IslandCodec<RustRangeInclusive<Bound>> {
        IslandCodec(
            encode: { (value: RustRangeInclusive<Bound>, writer: inout IslandWriter) throws(Panic) in
                try bound.encode(value.start, &writer)
                try bound.encode(value.end, &writer)
                writer.bool(value.exhausted)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> RustRangeInclusive<Bound> in
                let start = try bound.decode(&reader)
                let range = RustRangeInclusive(start, try bound.decode(&reader))
                range.exhausted = try IslandCodecs.bool.decode(&reader)
                return range
            })
    }

    /// `start..=end` of what the runtime does not step.
    public static func valueRangeInclusive<Bound>(_ bound: IslandCodec<Bound>) -> IslandCodec<ValueRangeInclusive<Bound>> {
        IslandCodec(
            encode: { (value: ValueRangeInclusive<Bound>, writer: inout IslandWriter) throws(Panic) in
                try bound.encode(value.start, &writer)
                try bound.encode(value.end, &writer)
                writer.bool(value.exhausted)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> ValueRangeInclusive<Bound> in
                let start = try bound.decode(&reader)
                var range = ValueRangeInclusive(start, try bound.decode(&reader))
                range.exhausted = try IslandCodecs.bool.decode(&reader)
                return range
            })
    }

    /// `start..` of what the runtime steps, which steps on with `checks`.
    public static func rangeFrom<Bound: RustStep>(
        _ bound: IslandCodec<Bound>, _ checks: OverflowChecks
    ) -> IslandCodec<RustRangeFrom<Bound>> {
        IslandCodec(
            encode: { (value: RustRangeFrom<Bound>, writer: inout IslandWriter) throws(Panic) in
                try bound.encode(value.start, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> RustRangeFrom<Bound> in
                RustRangeFrom(try bound.decode(&reader), checks)
            })
    }

    /// `start..` of what the runtime does not step.
    public static func valueRangeFrom<Held>(_ held: IslandCodec<Held>) -> IslandCodec<ValueRangeFrom<Held>> {
        IslandCodec(
            encode: { (value: ValueRangeFrom<Held>, writer: inout IslandWriter) throws(Panic) in
                try held.encode(value.start, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> ValueRangeFrom<Held> in ValueRangeFrom(try held.decode(&reader)) })
    }

    /// `..end`.
    public static func rangeTo<Held>(_ held: IslandCodec<Held>) -> IslandCodec<RustRangeTo<Held>> {
        IslandCodec(
            encode: { (value: RustRangeTo<Held>, writer: inout IslandWriter) throws(Panic) in
                try held.encode(value.end, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> RustRangeTo<Held> in RustRangeTo(try held.decode(&reader)) })
    }

    /// `..=end`.
    public static func rangeToInclusive<Held>(_ held: IslandCodec<Held>) -> IslandCodec<RustRangeToInclusive<Held>> {
        IslandCodec(
            encode: { (value: RustRangeToInclusive<Held>, writer: inout IslandWriter) throws(Panic) in
                try held.encode(value.end, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> RustRangeToInclusive<Held> in RustRangeToInclusive(try held.decode(&reader)) })
    }

    /// `cmp::Reverse<T>`.
    public static func reverse<Held>(_ held: IslandCodec<Held>) -> IslandCodec<Reverse<Held>> {
        IslandCodec(
            encode: { (value: Reverse<Held>, writer: inout IslandWriter) throws(Panic) in
                try held.encode(value._0, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Reverse<Held> in Reverse(try held.decode(&reader)) })
    }

    /// `..`, which holds nothing.
    public static var rangeFull: IslandCodec<RustRangeFull> {
        IslandCodec(
            encode: { (_: RustRangeFull, _: inout IslandWriter) throws(Panic) in },
            decode: { (_: inout IslandReader) throws(Panic) -> RustRangeFull in RustRangeFull() })
    }

    /// `ops::Bound<T>`.
    public static func bound<Held>(_ held: IslandCodec<Held>) -> IslandCodec<Bound<Held>> {
        IslandCodec(
            encode: { (value: Bound<Held>, writer: inout IslandWriter) throws(Panic) in
                switch value {
                case .Included(let end):
                    writer.variant(0)
                    try held.encode(end, &writer)
                case .Excluded(let end):
                    writer.variant(1)
                    try held.encode(end, &writer)
                case .Unbounded:
                    writer.variant(2)
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Bound<Held> in
                switch try reader.variant() {
                case 0: return .Included(try held.decode(&reader))
                case 1: return .Excluded(try held.decode(&reader))
                case 2: return .Unbounded
                case let variant:
                    fatalError("rydshift: the variant \(variant) of the island's answer names no case of a Bound")
                }
            })
    }
}

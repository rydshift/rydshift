/// The `SizeHint` of a reader, which Rust specializes by the reader's type: a byte slice's length,
/// `Empty`'s nothing, `Repeat`'s no end, `Take`'s, `Chain`'s and `BufReader`'s of what they read, a
/// `&mut`'s and a box's of what they reach, and no hint of any other. `Bytes::size_hint` is the reader's.
public protocol ReaderSizeHint {
    associatedtype Value
    static func lowerBound(_ reader: Value) -> Swift.UInt
    static func upperBound(_ reader: Value) -> Swift.UInt?
}

public enum SliceHint: ReaderSizeHint {
    public static func lowerBound(_ reader: ArraySlice<UInt8>) -> Swift.UInt { Swift.UInt(reader.count) }
    public static func upperBound(_ reader: ArraySlice<UInt8>) -> Swift.UInt? { Swift.UInt(reader.count) }
}

public enum EmptyHint: ReaderSizeHint {
    public static func lowerBound(_ reader: IoEmpty) -> Swift.UInt { 0 }
    public static func upperBound(_ reader: IoEmpty) -> Swift.UInt? { 0 }
}

public enum RepeatHint: ReaderSizeHint {
    public static func lowerBound(_ reader: IoRepeat) -> Swift.UInt { Swift.UInt.max }
    public static func upperBound(_ reader: IoRepeat) -> Swift.UInt? { nil }
}

/// What it reads, up to its limit; its limit where what it reads gives no bound.
public enum TakeHint<Inner: ReaderSizeHint>: ReaderSizeHint {
    public static func lowerBound(_ reader: IoTake<Inner.Value>) -> Swift.UInt {
        Swift.UInt(Swift.min(Swift.UInt64(Inner.lowerBound(reader.inner)), reader.limit))
    }

    public static func upperBound(_ reader: IoTake<Inner.Value>) -> Swift.UInt? {
        guard let upper = Inner.upperBound(reader.inner) else { return Swift.UInt(exactly: reader.limit) }
        return Swift.UInt(Swift.min(Swift.UInt64(upper), reader.limit))
    }
}

/// Both bounds summed: the lower wrapping, as the standard library is built, the upper none where
/// it overflows.
public enum ChainHint<First: ReaderSizeHint, Second: ReaderSizeHint>: ReaderSizeHint {
    public static func lowerBound(_ reader: IoChain<First.Value, Second.Value>) -> Swift.UInt {
        First.lowerBound(reader.first) &+ Second.lowerBound(reader.second)
    }

    public static func upperBound(_ reader: IoChain<First.Value, Second.Value>) -> Swift.UInt? {
        guard let first = First.upperBound(reader.first), let second = Second.upperBound(reader.second) else {
            return nil
        }
        let (sum, overflow) = first.addingReportingOverflow(second)
        return overflow ? nil : sum
    }
}

public enum MutRefHint<Inner: ReaderSizeHint>: ReaderSizeHint {
    public static func lowerBound(_ reader: MutRef<Inner.Value>) -> Swift.UInt { Inner.lowerBound(reader.value) }
    public static func upperBound(_ reader: MutRef<Inner.Value>) -> Swift.UInt? { Inner.upperBound(reader.value) }
}

public enum BoxHint<Inner: ReaderSizeHint>: ReaderSizeHint {
    public static func lowerBound(_ reader: Box<Inner.Value>) -> Swift.UInt { Inner.lowerBound(reader.value) }
    public static func upperBound(_ reader: Box<Inner.Value>) -> Swift.UInt? { Inner.upperBound(reader.value) }
}

/// The hint of every other type: nothing known.
public enum NoHint<Value>: ReaderSizeHint {
    public static func lowerBound(_ reader: Value) -> Swift.UInt { 0 }
    public static func upperBound(_ reader: Value) -> Swift.UInt? { nil }
}

/// What it reads and what it has read ahead summed, as a chain's bounds are.
public enum BufReaderHint<Inner: ReaderSizeHint>: ReaderSizeHint {
    public static func lowerBound(_ reader: BufReader<Inner.Value>) -> Swift.UInt {
        Inner.lowerBound(reader.inner) &+ Swift.UInt(reader.filled - reader.pos)
    }

    public static func upperBound(_ reader: BufReader<Inner.Value>) -> Swift.UInt? {
        guard let upper = Inner.upperBound(reader.inner) else { return nil }
        let (sum, overflowed) = Swift.UInt(reader.filled - reader.pos).addingReportingOverflow(upper)
        return overflowed ? nil : sum
    }
}

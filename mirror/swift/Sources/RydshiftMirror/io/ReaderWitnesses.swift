/// The derives and impls of the library's readers: a cursor's `Debug`, `Clone`, `PartialEq` and
/// `Default`, a `SeekFrom`'s, and the `Debug` of `io::empty`, `io::repeat`, `io::sink`, `Take` and
/// `Chain`.

extension Cursor {
    /// `#[derive(Debug)]`: `Cursor { inner: .., pos: .. }`.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Element {
        public typealias Value = Cursor<Element>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("Cursor"),
                [
                    (Str("inner"), debugValue(value.inner, Held.self)),
                    (Str("pos"), debugValue(value.pos, Integer<Swift.UInt64>.Debug.self)),
                ])
        }
    }

    /// A cursor of a clone of what it holds, at the same place; `clone_from` clones what it holds
    /// from the source's, in place.
    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == Element {
        public typealias Value = Cursor<Element>

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            Cursor(try Held.clone(value.inner, at: StdLocations.current.library.cursorCloneInner), pos: value.pos)
        }

        public static func cloneFrom(_ value: inout Value, _ source: Value, at location: Location) throws(Panic) {
            try Held.cloneFrom(&value.inner, source.inner, at: StdLocations.current.library.cursorCloneFromInner)
            value.pos = source.pos
        }

        public static func cloneFrom(_ value: MutRef<Value>, _ source: Value, at location: Location) throws(Panic) {
            var held = value.value
            try cloneFrom(&held, source, at: location)
        }
    }

    /// `#[derive(PartialEq, Eq)]`: what they hold, then their places.
    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == Element, Held.Other == Element {
        public typealias Value = Cursor<Element>
        public typealias Other = Cursor<Element>

        public static var isEq: Swift.Bool { Held.isEq }

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.eq(value.inner, other.inner, at: StdLocations.current.library.cursorEqInner)
                && value.pos == other.pos
        }
    }

    /// `#[derive(Default)]`: a cursor at the start of its type's default.
    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == Element {
        public typealias Value = Cursor<Element>

        public static func `default`() throws(Panic) -> Value { Cursor(try Held.default()) }
    }
}

extension SeekFrom {
    /// `#[derive(Debug)]`: `Start(..)`, `End(..)` or `Current(..)`.
    public enum Debug: DebugWitness {
        public typealias Value = SeekFrom

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .Start(let offset):
                return try Formatter.debugTuple(
                    formatter, Str("Start"), [debugValue(offset, Integer<Swift.UInt64>.Debug.self)])
            case .End(let offset):
                return try Formatter.debugTuple(
                    formatter, Str("End"), [debugValue(offset, Integer<Swift.Int64>.Debug.self)])
            case .Current(let offset):
                return try Formatter.debugTuple(
                    formatter, Str("Current"), [debugValue(offset, Integer<Swift.Int64>.Debug.self)])
            }
        }
    }

    public enum Clone: CloneWitness {
        public typealias Value = SeekFrom

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value { value }
    }

    public enum Copy: CopyWitness {
        public typealias Value = SeekFrom
    }

    /// `#[derive(PartialEq, Eq)]`: the same variant, at the same offset.
    public enum PartialEq: PartialEqWitness {
        public typealias Value = SeekFrom
        public typealias Other = SeekFrom

        public static var isEq: Swift.Bool { true }

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            switch (value, other) {
            case (.Start(let left), .Start(let right)): return left == right
            case (.End(let left), .End(let right)): return left == right
            case (.Current(let left), .Current(let right)): return left == right
            case (.Start, .End), (.Start, .Current), (.End, .Start), (.End, .Current), (.Current, .Start),
                (.Current, .End):
                return false
            }
        }
    }
}

/// The unit structs `Empty` and `Sink`: `#[derive(Clone, Copy, Debug, Default)]`, each written as
/// its name.
public protocol UnitReader {
    init()
    static var name: StaticString { get }
}

extension IoEmpty: UnitReader {
    public static var name: StaticString { "Empty" }
}

extension IoSink: UnitReader {
    public static var name: StaticString { "Sink" }
}

public enum UnitReaders<Unit: UnitReader> {
    public enum Debug: DebugWitness {
        public typealias Value = Unit

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str(Unit.name))
        }
    }

    public enum Clone: CloneWitness {
        public typealias Value = Unit

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value { value }
    }

    public enum Copy: CopyWitness {
        public typealias Value = Unit
    }

    public enum Default: DefaultWitness {
        public typealias Value = Unit

        public static func `default`() throws(Panic) -> Value { Unit() }
    }
}

extension IoRepeat {
    /// `Repeat`'s own `Debug`: `Repeat { .. }`.
    public enum Debug: DebugWitness {
        public typealias Value = IoRepeat

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("Repeat")).finishNonExhaustive()
        }
    }
}

extension IoTake {
    /// `#[derive(Debug)]`: `Take { inner: .., len: .., limit: .. }`.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Element {
        public typealias Value = IoTake<Element>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("Take"),
                [
                    (Str("inner"), debugValue(value.inner, Held.self)),
                    (Str("len"), debugValue(value.len, Integer<Swift.UInt64>.Debug.self)),
                    (Str("limit"), debugValue(value.limit, Integer<Swift.UInt64>.Debug.self)),
                ])
        }
    }
}

extension IoChain {
    /// `#[derive(Debug)]`: `Chain { first: .., second: .., done_first: .. }`.
    public enum Debug<First: DebugWitness, Second: DebugWitness>: DebugWitness
    where First.Value == Element, Second.Value == Output {
        public typealias Value = IoChain<Element, Output>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("Chain"),
                [
                    (Str("first"), debugValue(value.first, First.self)),
                    (Str("second"), debugValue(value.second, Second.self)),
                    (Str("done_first"), debugValue(value.doneFirst, Boolean.Debug.self)),
                ])
        }
    }
}

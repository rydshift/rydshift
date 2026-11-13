/// The witnesses of operating-system text and paths, and of what each is compared with: an
/// `OsStr` compared as `[u8]` compares its bytes, a path by its components; and of a path's parts,
/// iterators and errors.

/// One side of a comparison of text: what it is, read as bytes.
public protocol TextSide {
    associatedtype Value
    static func bytes(_ value: Value) -> [UInt8]
}

/// Operating-system text or a path, the bytes it is.
public enum BytesSide: TextSide {
    public static func bytes(_ value: Vec<UInt8>) -> [UInt8] { value.elements }
}

/// A `Cow` of text or of a path, what it borrows or owns.
public enum CowSide: TextSide {
    public static func bytes(_ value: Cow<Vec<UInt8>, Vec<UInt8>>) -> [UInt8] {
        switch value {
        case .Borrowed(let bytes), .Owned(let bytes): bytes.elements
        }
    }
}

/// A `str`, and a `String`, their UTF-8.
public enum StrSide: TextSide {
    public static func bytes(_ value: Str) -> [UInt8] { Array(value.bytes) }
}

public enum StringSide: TextSide {
    public static func bytes(_ value: RustString) -> [UInt8] { value.bytes }
}

extension OsStrs {
    public enum Debug: DebugWitness {
        public static func fmt(_ value: Vec<UInt8>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try PathText.debug(value.elements[...], formatter)
        }
    }

    /// `display()` of text or of a path.
    public enum Display: DisplayWitness {
        public static func fmt(_ value: Vec<UInt8>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try PathText.display(value.elements[...], formatter)
        }
    }

    public enum PartialEq<Left: TextSide, Right: TextSide>: PartialEqWitness {
        public static var isEq: Swift.Bool { true }

        public static func eq(_ value: Left.Value, _ other: Right.Value, at location: Location) throws(Panic) -> Swift.Bool {
            Left.bytes(value) == Right.bytes(other)
        }
    }

    public enum PartialOrd<Left: TextSide, Right: TextSide>: PartialOrdWitness {
        public static func partialCmp(_ value: Left.Value, _ other: Right.Value, at location: Location) throws(Panic)
            -> Ordering?
        {
            OsStrs.compare(Left.bytes(value), Right.bytes(other))
        }
    }

    public enum Ord: OrdWitness {
        public typealias Comparing = PartialOrd<BytesSide, BytesSide>

        public static func cmp(_ value: Vec<UInt8>, _ other: Vec<UInt8>) throws(Panic) -> Ordering {
            OsStrs.compare(value.elements, other.elements)
        }
    }

    /// `Hash for OsStr`: its bytes as `[u8]` hashes them.
    public enum Hash: HashWitness {
        public static func hash<State, Hashing: HasherWitness>(
            _ value: Vec<UInt8>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try PathOrder.hashBytes(value.elements, state, hashing)
        }
    }

    /// A clone of exactly its room; `clone_from` keeps the target's room.
    public enum Clone: CloneWitness {
        public static func clone(_ value: Vec<UInt8>, at location: Location) throws(Panic) -> Vec<UInt8> {
            OsStrs.toOsString(value)
        }

        public static func cloneFrom(_ value: inout Vec<UInt8>, _ source: Vec<UInt8>, at location: Location) throws(Panic) {
            try OsStrs.cloneInto(source, value)
        }
    }

    public enum Default: DefaultWitness {
        public static func `default`() throws(Panic) -> Vec<UInt8> { OsStrs.new() }
    }

    public enum FromStr: FromStrWitness {
        public typealias Err = Swift.Never

        public static func fromStr(_ text: Str) throws(Panic) -> RustResult<Vec<UInt8>, Swift.Never> {
            .ok(OsStrs.made(Array(text.bytes)))
        }

        public static func _dropErr(_ err: Swift.Never) throws(Panic) {}
    }

    /// `fmt::Write for OsString`: each piece of text pushed; `write_char` and `write_fmt` are the
    /// defaults.
    public enum FmtWrite: FmtWriteWitness {
        public static func writeStr(_ writer: MutRef<Vec<UInt8>>, _ text: Str) throws(Panic) -> FmtResult {
            try OsStrs.pushed(writer.value, text.bytes)
            return .ok(())
        }
    }
}

extension Paths {
    public typealias Debug = OsStrs.Debug
    public typealias Clone = OsStrs.Clone
    public typealias Default = OsStrs.Default
    public typealias FromStr = OsStrs.FromStr

    /// A path compared with any path, `OsStr` or text: by its components.
    public enum PartialEq<Left: TextSide, Right: TextSide>: PartialEqWitness {
        public static var isEq: Swift.Bool { true }

        public static func eq(_ value: Left.Value, _ other: Right.Value, at location: Location) throws(Panic) -> Swift.Bool {
            PathOrder.equal(PathComponents(OsStrs.made(Left.bytes(value))), PathComponents(OsStrs.made(Right.bytes(other))))
        }
    }

    public enum PartialOrd<Left: TextSide, Right: TextSide>: PartialOrdWitness {
        public static func partialCmp(_ value: Left.Value, _ other: Right.Value, at location: Location) throws(Panic)
            -> Ordering?
        {
            PathOrder.compare(PathComponents(OsStrs.made(Left.bytes(value))), PathComponents(OsStrs.made(Right.bytes(other))))
        }
    }

    public enum Ord: OrdWitness {
        public typealias Comparing = PartialOrd<BytesSide, BytesSide>

        public static func cmp(_ value: Vec<UInt8>, _ other: Vec<UInt8>) throws(Panic) -> Ordering {
            PathOrder.compare(PathComponents(value), PathComponents(other))
        }
    }

    public enum Hash: HashWitness {
        public static func hash<State, Hashing: HasherWitness>(
            _ value: Vec<UInt8>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try PathOrder.hash(value.elements, state, hashing)
        }
    }
}

/// The witnesses of what a path is made of, of its iterators and of its errors, each as Rust
/// derives or writes it.

extension PathPrefix {
    public enum Debug: DebugWitness {
        public static func fmt(_ value: PathPrefix, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let bytes = { (text: Vec<UInt8>) in debugValue(text, OsStrs.Debug.self) }
            let disk = { (letter: UInt8) in debugValue(letter, Integer<UInt8>.Debug.self) }
            switch value {
            case .Verbatim(let text): return try Formatter.debugTuple(formatter, Str("Verbatim"), [bytes(text)])
            case .VerbatimUNC(let server, let share):
                return try Formatter.debugTuple(formatter, Str("VerbatimUNC"), [bytes(server), bytes(share)])
            case .VerbatimDisk(let letter): return try Formatter.debugTuple(formatter, Str("VerbatimDisk"), [disk(letter)])
            case .DeviceNS(let text): return try Formatter.debugTuple(formatter, Str("DeviceNS"), [bytes(text)])
            case .UNC(let server, let share):
                return try Formatter.debugTuple(formatter, Str("UNC"), [bytes(server), bytes(share)])
            case .Disk(let letter): return try Formatter.debugTuple(formatter, Str("Disk"), [disk(letter)])
            }
        }
    }

    public typealias Clone = Copied<PathPrefix>
    public typealias Copy = Copied<PathPrefix>

    public enum PartialEq: PartialEqWitness {
        public static var isEq: Swift.Bool { true }
        public static func eq(_ value: PathPrefix, _ other: PathPrefix, at location: Location) throws(Panic) -> Swift.Bool {
            PathOrder.compare(value, other) == .Equal
        }
    }

    public enum PartialOrd: PartialOrdWitness {
        public static func partialCmp(_ value: PathPrefix, _ other: PathPrefix, at location: Location) throws(Panic)
            -> Ordering?
        {
            PathOrder.compare(value, other)
        }
    }

    public enum Ord: OrdWitness {
        public typealias Comparing = PartialOrd
        public static func cmp(_ value: PathPrefix, _ other: PathPrefix) throws(Panic) -> Ordering {
            PathOrder.compare(value, other)
        }
    }

    /// Derived: its discriminant as an `isize`, then what it holds.
    public enum Hash: HashWitness {
        public static func hash<State, Hashing: HasherWitness>(
            _ value: PathPrefix, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeIsize(state, value.variant)
            switch value {
            case .VerbatimDisk(let letter), .Disk(let letter): try Hashing.writeU8(state, letter)
            case .Verbatim(let text), .DeviceNS(let text): try PathOrder.hashBytes(text.elements, state, hashing)
            case .VerbatimUNC(let server, let share), .UNC(let server, let share):
                try PathOrder.hashBytes(server.elements, state, hashing)
                try PathOrder.hashBytes(share.elements, state, hashing)
            }
        }
    }
}

extension PrefixComponent {
    public enum Debug: DebugWitness {
        public static func fmt(_ value: PrefixComponent, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("PrefixComponent"),
                [
                    (Str("raw"), debugValue(value.raw, OsStrs.Debug.self)),
                    (Str("parsed"), debugValue(value.parsed, PathPrefix.Debug.self)),
                ])
        }
    }

    public typealias Clone = Copied<PrefixComponent>
    public typealias Copy = Copied<PrefixComponent>

    public enum PartialEq: PartialEqWitness {
        public static var isEq: Swift.Bool { true }
        public static func eq(_ value: PrefixComponent, _ other: PrefixComponent, at location: Location) throws(Panic)
            -> Swift.Bool
        {
            PathOrder.compare(value.parsed, other.parsed) == .Equal
        }
    }

    public enum PartialOrd: PartialOrdWitness {
        public static func partialCmp(_ value: PrefixComponent, _ other: PrefixComponent, at location: Location)
            throws(Panic) -> Ordering?
        {
            PathOrder.compare(value.parsed, other.parsed)
        }
    }

    public enum Ord: OrdWitness {
        public typealias Comparing = PartialOrd
        public static func cmp(_ value: PrefixComponent, _ other: PrefixComponent) throws(Panic) -> Ordering {
            PathOrder.compare(value.parsed, other.parsed)
        }
    }

    public enum Hash: HashWitness {
        public static func hash<State, Hashing: HasherWitness>(
            _ value: PrefixComponent, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try PathPrefix.Hash.hash(value.parsed, state, hashing)
        }
    }
}

extension PathComponent {
    public enum Debug: DebugWitness {
        public static func fmt(_ value: PathComponent, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .Prefix(let prefix):
                try Formatter.debugTuple(formatter, Str("Prefix"), [debugValue(prefix, PrefixComponent.Debug.self)])
            case .Normal(let name):
                try Formatter.debugTuple(formatter, Str("Normal"), [debugValue(name, OsStrs.Debug.self)])
            case .RootDir: try formatter.writeStr(Str("RootDir"))
            case .CurDir: try formatter.writeStr(Str("CurDir"))
            case .ParentDir: try formatter.writeStr(Str("ParentDir"))
            }
        }
    }

    public typealias Clone = Copied<PathComponent>
    public typealias Copy = Copied<PathComponent>

    public enum PartialEq: PartialEqWitness {
        public static var isEq: Swift.Bool { true }
        public static func eq(_ value: PathComponent, _ other: PathComponent, at location: Location) throws(Panic)
            -> Swift.Bool
        {
            PathOrder.compare(value, other) == .Equal
        }
    }

    public enum PartialOrd: PartialOrdWitness {
        public static func partialCmp(_ value: PathComponent, _ other: PathComponent, at location: Location)
            throws(Panic) -> Ordering?
        {
            PathOrder.compare(value, other)
        }
    }

    public enum Ord: OrdWitness {
        public typealias Comparing = PartialOrd
        public static func cmp(_ value: PathComponent, _ other: PathComponent) throws(Panic) -> Ordering {
            PathOrder.compare(value, other)
        }
    }

    public enum Hash: HashWitness {
        public static func hash<State, Hashing: HasherWitness>(
            _ value: PathComponent, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeIsize(state, value.variant)
            switch value {
            case .Normal(let name): try PathOrder.hashBytes(name.elements, state, hashing)
            case .Prefix(let prefix): try PrefixComponent.Hash.hash(prefix, state, hashing)
            case .RootDir, .CurDir, .ParentDir: break
            }
        }
    }
}

extension PathComponents {
    /// `Components(..)`: what is left of the path, as the list of its components.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: PathComponents, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let listed = DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                try DebugList(inner, open: "[", close: "]").entries(PathComponents(value.asPath()), PathComponent.Debug.self)
                    .finish()
            }
            return try Formatter.debugTuple(formatter, Str("Components"), [listed])
        }
    }

    public enum Clone: CloneWitness {
        public static func clone(_ value: PathComponents, at location: Location) throws(Panic) -> PathComponents {
            value.copied()
        }
    }

    public enum PartialEq: PartialEqWitness {
        public static var isEq: Swift.Bool { true }
        public static func eq(_ value: PathComponents, _ other: PathComponents, at location: Location) throws(Panic)
            -> Swift.Bool
        {
            PathOrder.equal(value, other)
        }
    }

    public enum PartialOrd: PartialOrdWitness {
        public static func partialCmp(_ value: PathComponents, _ other: PathComponents, at location: Location)
            throws(Panic) -> Ordering?
        {
            PathOrder.compare(value, other)
        }
    }

    public enum Ord: OrdWitness {
        public typealias Comparing = PartialOrd
        public static func cmp(_ value: PathComponents, _ other: PathComponents) throws(Panic) -> Ordering {
            PathOrder.compare(value, other)
        }
    }
}

extension PathIter {
    /// `Iter(..)`: what is left of the path, as the list of its components' text.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: PathIter, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let listed = DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                try DebugList(inner, open: "[", close: "]").entries(Paths.iter(value.asPath()), OsStrs.Debug.self).finish()
            }
            return try Formatter.debugTuple(formatter, Str("Iter"), [listed])
        }
    }

    public enum Clone: CloneWitness {
        public static func clone(_ value: PathIter, at location: Location) throws(Panic) -> PathIter {
            PathIter(value.inner.copied())
        }
    }
}

extension PathAncestors {
    /// `Ancestors { next: .. }`, as it derives `Debug`.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: PathAncestors, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("Ancestors"),
                [(Str("next"), debugValue(value.following, Option<Vec<UInt8>>.Debug<OsStrs.Debug>.self))])
        }
    }

    public enum Clone: CloneWitness {
        public static func clone(_ value: PathAncestors, at location: Location) throws(Panic) -> PathAncestors {
            PathAncestors(value.following, parentOf: value.parentOf)
        }
    }

    public typealias Copy = Clone
}

extension StripPrefixError {
    /// `StripPrefixError(())`, which writes `prefix not found` as text, padded.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: StripPrefixError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let unit = DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in try inner.pad(Array("()".utf8)) }
            return try Formatter.debugTuple(formatter, Str("StripPrefixError"), [unit])
        }
    }

    public enum Display: DisplayWitness {
        public static func fmt(_ value: StripPrefixError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.pad(Array("prefix not found".utf8))
        }
    }

    public typealias Clone = Copied<StripPrefixError>
    public typealias PartialEq = Primitive<StripPrefixError>
}

extension NormalizeError {
    public enum Debug: DebugWitness {
        public static func fmt(_ value: NormalizeError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str("NormalizeError"))
        }
    }

    public enum Display: DisplayWitness {
        public static func fmt(_ value: NormalizeError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str("parent reference `..` points outside of base directory"))
        }
    }

    public typealias PartialEq = Primitive<NormalizeError>
}

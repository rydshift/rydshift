/// What operating-system text and a path are viewed as and made of: text's UTF-8, a `Cow`'s
/// bytes, a part's or an iterator's text, the iterator a borrowed path is iterated by, and what
/// `to_owned` makes of one.

extension OsStrs {
    /// `AsRef<OsStr>` and `AsRef<Path>` of a `str`: its UTF-8.
    public enum OfStr: AsRefWitness {
        public static func asRef(_ value: Str) throws(Panic) -> Vec<UInt8> { OsStrs.ofText(value) }
    }

    /// Of a `String`: its UTF-8.
    public enum OfString: AsRefWitness {
        public static func asRef(_ value: RustString) throws(Panic) -> Vec<UInt8> { OsStrs.ofString(value) }
    }

    /// Of a `Cow` of text: what it borrows or owns.
    public enum OfCow: AsRefWitness {
        public static func asRef(_ value: Cow<Vec<UInt8>, Vec<UInt8>>) throws(Panic) -> Vec<UInt8> {
            switch value {
            case .Borrowed(let bytes), .Owned(let bytes): bytes
            }
        }
    }

    /// `ToOwned for OsStr` and `for Path`: a buffer of a copy, which a borrow of is the bytes.
    public enum ToOwned: ToOwnedWitness {
        public static func toOwned(_ value: Vec<UInt8>) throws(Panic) -> Vec<UInt8> { OsStrs.toOsString(value) }
        public static func borrow(_ owned: Vec<UInt8>) throws(Panic) -> Vec<UInt8> { owned }

        /// The buffer cleared and the bytes pushed onto it, keeping its room.
        public static func cloneInto(
            _ value: Vec<UInt8>, _ target: MutRef<Vec<UInt8>>, _ dropping: ((Vec<UInt8>) throws(Panic) -> Void)?
        ) throws(Panic) {
            try OsStrs.cloneInto(value, target.value)
        }
    }
}

extension PathComponent {
    /// `AsRef<OsStr>` and `AsRef<Path>` of a component: its text.
    public enum AsOsStr: AsRefWitness {
        public static func asRef(_ value: PathComponent) throws(Panic) -> Vec<UInt8> { value.asOsStr() }
    }
}

extension PathComponents {
    /// `AsRef<Path>` and `AsRef<OsStr>` of a path's components: what is left of the path.
    public enum AsPath: AsRefWitness {
        public static func asRef(_ value: PathComponents) throws(Panic) -> Vec<UInt8> { value.asPath() }
    }
}

extension PathIter {
    public enum AsPath: AsRefWitness {
        public static func asRef(_ value: PathIter) throws(Panic) -> Vec<UInt8> { value.asPath() }
    }
}

extension Paths {
    /// `IntoIterator for &Path` and `for &PathBuf`: `iter`.
    public enum IntoIterator: IntoIteratorWitness {
        public typealias Value = Vec<UInt8>
        public typealias Item = Vec<UInt8>
        public typealias IntoIter = PathIter
        public typealias IntoIterBound0 = IteratingAs<Vec<UInt8>, PathIter>

        public static func intoIter(_ value: Vec<UInt8>) throws(Panic) -> PathIter { Paths.iter(value) }
        public static func _dropValue(_ iterable: Vec<UInt8>) throws(Panic) {}
    }
}

extension OsStrs {
    /// `Index<RangeFull>` and `IndexMut<RangeFull>` of an `OsString`: the text it owns, in place.
    public enum Index: IndexWitness {
        public static func index(_ value: Vec<UInt8>, _ index: RustRangeFull, at location: Location) throws(Panic)
            -> Vec<UInt8>
        {
            value
        }
    }

    public enum IndexMut: IndexMutWitness {
        public typealias Bound0 = Index

        public static func indexMut(_ value: MutRef<Vec<UInt8>>, _ index: RustRangeFull, at location: Location)
            throws(Panic) -> Vec<UInt8>
        {
            value.value
        }
    }
}

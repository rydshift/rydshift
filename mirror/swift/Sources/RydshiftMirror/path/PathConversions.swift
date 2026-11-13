/// The conversions of operating-system text and paths: a buffer of what a borrow views, a
/// `String`'s bytes in its room, a box's or a `Cow`'s bytes, and the boxes, shared pointers and
/// `Cow`s made of the text.

extension OsStrs {
    /// `From<&T> for OsString` and `for PathBuf`, `T: AsRef<OsStr>`: a copy of what it views.
    public enum FromViewed<Source, Viewed: AsRefWitness>: FromWitness
    where Viewed.Value == Source, Viewed.Target == Vec<UInt8> {
        public static func from(_ value: Source) throws(Panic) -> Vec<UInt8> {
            OsStrs.toOsString(try Viewed.asRef(value))
        }
    }

    /// `From<String>`: its bytes in its room.
    public enum FromString: FromWitness {
        public static func from(_ value: RustString) throws(Panic) -> Vec<UInt8> { OsStrs.fromString(value) }
    }

    /// `From<Box<OsStr>>` and `From<Box<Path>>`.
    public enum FromBoxed: FromWitness {
        public static func from(_ value: Box<Vec<UInt8>>) throws(Panic) -> Vec<UInt8> { OsStrs.fromBoxed(value) }
    }

    /// `From<Cow<OsStr>>` and `From<Cow<Path>>`.
    public enum FromCow: FromWitness {
        public static func from(_ value: Cow<Vec<UInt8>, Vec<UInt8>>) throws(Panic) -> Vec<UInt8> {
            OsStrs.fromCow(value)
        }
    }

    /// `From<OsString> for Box<OsStr>`, and a path's.
    public enum IntoBoxed: FromWitness {
        public static func from(_ value: Vec<UInt8>) throws(Panic) -> Box<Vec<UInt8>> { OsStrs.intoBoxed(value) }
    }

    /// `From<&OsStr> for Box<OsStr>`, and a path's: a box of a copy.
    public enum Boxed: FromWitness {
        public static func from(_ value: Vec<UInt8>) throws(Panic) -> Box<Vec<UInt8>> { OsStrs.boxed(value) }
    }

    /// `From<Cow<OsStr>> for Box<OsStr>`, and a path's.
    public enum BoxedCow: FromWitness {
        public static func from(_ value: Cow<Vec<UInt8>, Vec<UInt8>>) throws(Panic) -> Box<Vec<UInt8>> {
            OsStrs.boxedCow(value)
        }
    }

    /// `From` of text or a buffer of it for `Rc` and `Arc`: a pointer to a copy.
    public enum Shared: FromWitness {
        public static func from(_ value: Vec<UInt8>) throws(Panic) -> Rc<Vec<UInt8>> { Rc(OsStrs.toOsString(value)) }
    }

    /// `From` of a buffer for a `Cow`, which owns it, and of a borrow, which it borrows.
    public enum CowOwned: FromWitness {
        public static func from(_ value: Vec<UInt8>) throws(Panic) -> Cow<Vec<UInt8>, Vec<UInt8>> { .Owned(value) }
    }

    public enum CowBorrowed: FromWitness {
        public static func from(_ value: Vec<UInt8>) throws(Panic) -> Cow<Vec<UInt8>, Vec<UInt8>> { .Borrowed(value) }
    }

    /// `TryFrom<&OsStr> for &str`.
    public enum TryIntoStr: TryFromWitness {
        public typealias Error = Utf8Error

        public static func tryFrom(_ value: Vec<UInt8>) throws(Panic) -> RustResult<Str, Utf8Error> {
            OsStrs.tryIntoStr(value)
        }

        public static func _dropError(_ error: Utf8Error) throws(Panic) {}
    }
}

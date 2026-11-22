/// The witnesses of the standard library's impls of C strings: what each writes, compares,
/// hashes, clones and makes of nothing, how one is viewed and indexed, and what each converts to
/// and from.

extension CStrs {
    /// `Debug for CStr` and `for CString`, and `Debug for c_str::Display`.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: Vec<UInt8>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try CStrs.debug(CStrs.content(value), formatter)
        }
    }

    /// `Display for c_str::Display`, `ByteStr`'s: each run of bytes that is not UTF-8 one U+FFFD,
    /// cut to the precision and padded to the width.
    public enum Display: DisplayWitness {
        public static func fmt(_ value: Vec<UInt8>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try PathText.display(CStrs.content(value), formatter)
        }
    }

    /// C strings, or a `Cow` of one, compared by their bytes.
    public enum PartialEq<Left: TextSide, Right: TextSide>: PartialEqWitness {
        public static var isEq: Swift.Bool { true }

        public static func eq(_ value: Left.Value, _ other: Right.Value, at location: Location) throws(Panic) -> Swift.Bool {
            Left.bytes(value) == Right.bytes(other)
        }
    }

    /// `PartialOrd for CStr` compares the bytes before the nul, as `CString`'s derive compares
    /// them with it, which no other byte is less than.
    public enum PartialOrd: PartialOrdWitness {
        public static func partialCmp(_ value: Vec<UInt8>, _ other: Vec<UInt8>, at location: Location) throws(Panic)
            -> Ordering?
        {
            OsStrs.compare(value.elements, other.elements)
        }
    }

    public enum Ord: OrdWitness {
        public typealias Comparing = PartialOrd

        public static func cmp(_ value: Vec<UInt8>, _ other: Vec<UInt8>) throws(Panic) -> Ordering {
            OsStrs.compare(value.elements, other.elements)
        }
    }

    /// Both derives hash the bytes with the nul, as `[u8]` hashes them.
    public enum Hash: HashWitness {
        public static func hash<State, Hashing: HasherWitness>(
            _ value: Vec<UInt8>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try PathOrder.hashBytes(value.elements, state, hashing)
        }
    }

    /// `Clone for CString`, its derive's: a copy of the box.
    public enum Clone: CloneWitness {
        public static func clone(_ value: Vec<UInt8>, at location: Location) throws(Panic) -> Vec<UInt8> {
            CStrs.toOwned(value)
        }
    }

    /// `Clone for Box<CStr>`.
    public enum BoxClone: CloneWitness {
        public static func clone(_ value: Box<Vec<UInt8>>, at location: Location) throws(Panic) -> Box<Vec<UInt8>> {
            CStrs.boxed(value.value)
        }
    }

    /// `Default for CString` and `for &CStr`: the C string of no bytes.
    public enum Default: DefaultWitness {
        public static func `default`() throws(Panic) -> Vec<UInt8> { CStrs.empty() }
    }

    public enum BoxDefault: DefaultWitness {
        public static func `default`() throws(Panic) -> Box<Vec<UInt8>> { Box(CStrs.empty()) }
    }

    public enum RcDefault: DefaultWitness {
        public static func `default`() throws(Panic) -> Rc<Vec<UInt8>> { Rc(CStrs.empty()) }
    }

    /// `FromStr for CString`: `CString::new` of the text.
    public enum FromStr: FromStrWitness {
        public static func fromStr(_ text: Str) throws(Panic) -> RustResult<Vec<UInt8>, NulError> {
            CStrs.fromStr(text)
        }

        public static func _dropErr(_ err: NulError) throws(Panic) {}
    }

    /// `ToOwned for CStr`: a `CString` of a copy, which a borrow of is the bytes.
    public enum ToOwned: ToOwnedWitness {
        public static func toOwned(_ value: Vec<UInt8>) throws(Panic) -> Vec<UInt8> { CStrs.toOwned(value) }
        public static func borrow(_ owned: Vec<UInt8>) throws(Panic) -> Vec<UInt8> { owned }
    }

    /// `Index<RangeFull> for CString`: the C string it owns.
    public enum Index: IndexWitness {
        public static func index(_ value: Vec<UInt8>, _ index: RustRangeFull, at location: Location) throws(Panic)
            -> Vec<UInt8>
        {
            value
        }
    }

    /// `From<&CStr> for CString`: a copy.
    public enum FromBorrowed: FromWitness {
        public static func from(_ value: Vec<UInt8>) throws(Panic) -> Vec<UInt8> { CStrs.toOwned(value) }
    }

    /// `From<Cow<CStr>> for CString`.
    public enum FromCow: FromWitness {
        public static func from(_ value: Cow<Vec<UInt8>, Vec<UInt8>>) throws(Panic) -> Vec<UInt8> {
            CStrs.fromCow(value)
        }
    }

    /// `From<Box<CStr>> for CString`.
    public enum FromBoxed: FromWitness {
        public static func from(_ value: Box<Vec<UInt8>>) throws(Panic) -> Vec<UInt8> { CStrs.fromBoxed(value) }
    }

    /// `From<Vec<NonZero<u8>>> for CString`, whose bytes Swift holds as the integers.
    public enum FromNonZero: FromWitness {
        public static func from(_ value: Vec<UInt8>) throws(Panic) -> Vec<UInt8> { CStrs.fromNonZero(value) }
    }

    /// `From<CString> for Vec<u8>`: `into_bytes`.
    public enum IntoVec: FromWitness {
        public static func from(_ value: Vec<UInt8>) throws(Panic) -> Vec<UInt8> { CStrs.intoBytes(value) }
    }

    /// `From<CString> for Box<CStr>`.
    public enum IntoBoxed: FromWitness {
        public static func from(_ value: Vec<UInt8>) throws(Panic) -> Box<Vec<UInt8>> { CStrs.intoBoxed(value) }
    }

    /// `From<&CStr> for Box<CStr>`, and of a `&mut CStr`: a box of a copy.
    public enum Boxed: FromWitness {
        public static func from(_ value: Vec<UInt8>) throws(Panic) -> Box<Vec<UInt8>> { CStrs.boxed(value) }
    }

    /// `From<Cow<CStr>> for Box<CStr>`.
    public enum BoxedCow: FromWitness {
        public static func from(_ value: Cow<Vec<UInt8>, Vec<UInt8>>) throws(Panic) -> Box<Vec<UInt8>> {
            CStrs.boxedCow(value)
        }
    }

    /// `From` of a C string or a borrow of one for `Rc` and `Arc`: a new allocation of a copy.
    public enum Shared: FromWitness {
        public static func from(_ value: Vec<UInt8>) throws(Panic) -> Rc<Vec<UInt8>> { CStrs.shared(value) }
    }

    /// `From<CString> for Cow<CStr>`, which owns it, and of a borrow, which it borrows.
    public enum CowOwned: FromWitness {
        public static func from(_ value: Vec<UInt8>) throws(Panic) -> Cow<Vec<UInt8>, Vec<UInt8>> { .Owned(value) }
    }

    public enum CowBorrowed: FromWitness {
        public static func from(_ value: Vec<UInt8>) throws(Panic) -> Cow<Vec<UInt8>, Vec<UInt8>> { .Borrowed(value) }
    }

    /// `TryFrom<CString> for String`: `into_string`.
    public enum IntoString: TryFromWitness {
        public typealias Error = IntoStringError

        public static func tryFrom(_ value: Vec<UInt8>) throws(Panic) -> RustResult<RustString, IntoStringError> {
            CStrs.intoString(value)
        }

        public static func _dropError(_ error: IntoStringError) throws(Panic) {}
    }
}

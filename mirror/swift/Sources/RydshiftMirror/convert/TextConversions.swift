// The standard library's `From` impls that make text, or what holds it, of text: each reads the
// text out of what it converts by a `TextRead`, which names how Swift holds the source.

/// How text is read out of a value of `Value`: a `str` is itself, a `&mut str` the text it lends,
/// a `String` (or a shared borrow of one) its text, and a boxed `str` what the box holds.
public protocol TextRead {
    associatedtype Value
    static func text(_ value: Value) -> Str
}

public enum ReadStr: TextRead {
    public static func text(_ value: Str) -> Str { value }
}

public enum ReadMutStr: TextRead {
    public static func text(_ value: MutRef<Str>) -> Str { value.value }
}

public enum ReadString: TextRead {
    public static func text(_ value: RustString) -> Str { value.str }
}

public enum ReadBoxStr: TextRead {
    public static func text(_ value: Box<Str>) -> Str { value.value }
}

/// `From<&str>`, `From<&mut str>`, `From<&String>` and `From<Box<str>>` of `String`: a copy of
/// the text, as long as it.
public enum StringOfText<Read: TextRead>: FromWitness {
    public typealias Value = RustString
    public typealias Source = Read.Value

    public static func from(_ value: Read.Value) throws(Panic) -> RustString { RustString(Read.text(value)) }
}

/// `From<&str>`, `From<&mut str>` and `From<String>` of `Box<str>`.
public enum BoxOfText<Read: TextRead>: FromWitness {
    public typealias Value = Box<Str>
    public typealias Source = Read.Value

    public static func from(_ value: Read.Value) throws(Panic) -> Box<Str> { Box(Read.text(value)) }
}

/// `From<&str>`, `From<&mut str>`, `From<String>` and `From<Box<str>>` of `Rc<str>` and
/// `Arc<str>`.
public enum RcOfText<Read: TextRead>: FromWitness {
    public typealias Value = Rc<Str>
    public typealias Source = Read.Value

    public static func from(_ value: Read.Value) throws(Panic) -> Rc<Str> { Rc(Read.text(value)) }
}

/// `From<&str>` and `From<&String>` of `Vec<u8>`: a copy of the text's bytes, with room for
/// exactly them.
public enum BytesOfText<Read: TextRead, Items: TableItemsKind>: FromWitness {
    public typealias Value = Vec<Swift.UInt8>
    public typealias Source = Read.Value

    public static func from(_ value: Read.Value) throws(Panic) -> Vec<Swift.UInt8> {
        Vec(elements: Swift.Array(Read.text(value).bytes), growth: VecGrowth(Items.self))
    }
}

/// `From<Cow<str>>` of `String`: the string it owns, or a copy of the text it borrows.
public enum StringOfCow: FromWitness {
    public typealias Value = RustString
    public typealias Source = Cow<Str, RustString>

    public static func from(_ value: Cow<Str, RustString>) throws(Panic) -> RustString { value.intoString() }
}

/// `From<Cow<str>>` of `Box<str>`.
public enum BoxOfCowText: FromWitness {
    public typealias Value = Box<Str>
    public typealias Source = Cow<Str, RustString>

    public static func from(_ value: Cow<Str, RustString>) throws(Panic) -> Box<Str> {
        Box(value.intoString().str)
    }
}

/// `From<Cow<str>>` of `Rc<str>` and `Arc<str>`.
public enum RcOfCowText: FromWitness {
    public typealias Value = Rc<Str>
    public typealias Source = Cow<Str, RustString>

    public static func from(_ value: Cow<Str, RustString>) throws(Panic) -> Rc<Str> {
        Rc(value.intoString().str)
    }
}

/// `From<&str>` and `From<&String>` of `Cow<str>`: a borrow of the text.
public enum CowOfText<Read: TextRead>: FromWitness {
    public typealias Value = Cow<Str, RustString>
    public typealias Source = Read.Value

    public static func from(_ value: Read.Value) throws(Panic) -> Cow<Str, RustString> {
        .Borrowed(Read.text(value))
    }
}

/// `From<String>` of `Cow<str>` and `From<Vec<T>>` of `Cow<[T]>`: what it owns.
public enum CowOfOwned<Borrow, Owner>: FromWitness {
    public typealias Value = Cow<Borrow, Owner>
    public typealias Source = Owner

    public static func from(_ value: Owner) throws(Panic) -> Cow<Borrow, Owner> { .Owned(value) }
}

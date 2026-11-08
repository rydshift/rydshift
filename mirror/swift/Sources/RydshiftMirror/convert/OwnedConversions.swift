/// `From<T> for Box<T>`.
public enum BoxFromValue<Held>: FromWitness {
    public typealias Value = Box<Held>
    public typealias Source = Held

    public static func from(_ value: Held) throws(Panic) -> Box<Held> { Box(value) }
}

/// `From<T> for Option<T>`: `Some` of the value.
public enum OptionFromValue<Held>: FromWitness {
    public typealias Value = Held?
    public typealias Source = Held

    @inlinable
    public static func from(_ value: Held) throws(Panic) -> Held? { .some(value) }
}

/// `From<[T; N]> for Box<[T]>`.
public enum BoxSliceFromArray<Element>: FromWitness {
    public typealias Value = Box<ArraySlice<Element>>
    public typealias Source = [Element]

    public static func from(_ value: [Element]) throws(Panic) -> Box<ArraySlice<Element>> {
        Box(value[...])
    }
}

/// `From<&str> for Box<str>`.
public enum BoxStrFromStr: FromWitness {
    public typealias Value = Box<Str>
    public typealias Source = Str

    public static func from(_ value: Str) throws(Panic) -> Box<Str> { Box(value) }
}

/// `From<char> for String`.
public enum StringFromChar: FromWitness {
    public typealias Value = RustString
    public typealias Source = Unicode.Scalar

    public static func from(_ value: Unicode.Scalar) throws(Panic) -> RustString {
        RustString(char: value)
    }
}

/// `From<String> for Vec<u8>`, preserving the allocation's capacity.
public enum StringIntoVec: FromWitness {
    public typealias Value = Vec<UInt8>
    public typealias Source = RustString

    public static func from(_ value: RustString) throws(Panic) -> Vec<UInt8> {
        Vec(elements: value.bytes, growth: .bytes, cap: value.cap)
    }
}

/// `TryFrom<Vec<u8>> for String`.
public enum StringTryFromVec: TryFromWitness {
    public typealias Value = RustString
    public typealias Source = Vec<UInt8>
    public typealias Error = FromUtf8Error

    public static func tryFrom(
        _ value: Vec<UInt8>
    ) throws(Panic) -> RustResult<RustString, FromUtf8Error> {
        RustString.fromUtf8(value)
    }

    public static func _dropError(_ error: FromUtf8Error) throws(Panic) {}
}

/// `From<&String> for String` and `From<&mut str> for String`: a copy of the text.
public enum StringFromString: FromWitness {
    public typealias Value = RustString
    public typealias Source = RustString

    public static func from(_ value: RustString) throws(Panic) -> RustString { RustString(value.str) }
}

/// `From<VecDeque<T>> for Vec<T>`: the deque's buffer, its elements made contiguous.
public enum VecFromDeque<Element>: FromWitness {
    public typealias Value = Vec<Element>
    public typealias Source = VecDeque<Element>

    public static func from(_ value: VecDeque<Element>) throws(Panic) -> Vec<Element> { value.intoVec() }
}

/// `From<BinaryHeap<T>> for Vec<T>`: the heap's buffer, in the heap's order.
public enum VecFromHeap<Element>: FromWitness {
    public typealias Value = Vec<Element>
    public typealias Source = BinaryHeap<Element>

    public static func from(_ value: BinaryHeap<Element>) throws(Panic) -> Vec<Element> { value.intoVec() }
}

/// `From<ErrorKind> for io::Error`: an error of that kind alone.
public enum IoErrorFromKind: FromWitness {
    public typealias Value = IoError
    public typealias Source = Swift.String

    public static func from(_ value: Swift.String) throws(Panic) -> IoError { IoError.fromKind(value) }
}

/// `From<u8> for ExitCode`.
public enum ExitCodeFromByte: FromWitness {
    public typealias Value = ExitCode
    public typealias Source = Swift.UInt8

    public static func from(_ value: Swift.UInt8) throws(Panic) -> ExitCode { ExitCode.from(value) }
}

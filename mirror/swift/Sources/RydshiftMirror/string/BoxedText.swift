// A `Box<str>` of a crate that reads where text lies. One made of borrowed text and a clone hold a
// copy in storage of their own, as Rust's allocate a buffer of exactly the text; a string made of
// boxed text lies where the box's text did (`KeptBuffers.swift`).

extension Str {
    /// The text copied into storage of its own (`OwnedBytes.swift`).
    var ownedCopy: Str {
        Str(bytes: ownedBytes[...])
    }
}

extension RustString {
    /// `Box<str>::from` of borrowed text: a box of a copy of its own.
    public static func placedBoxedCopy(_ text: Str) -> Box<Str> {
        Box(text.ownedCopy)
    }

    /// `Clone` of boxed text: a box of a copy of its own.
    public enum BoxedTextClone: CloneWitness {
        public typealias Value = Box<Str>

        public static func clone(_ value: Box<Str>, at location: Location) throws(Panic) -> Box<Str> {
            Box(value.value.ownedCopy)
        }
    }

    /// `From<Box<str>>` of `String`: the box's buffer, where it lies.
    public enum OfBoxedText: FromWitness {
        public typealias Value = RustString
        public typealias Source = Box<Str>

        public static func from(_ value: Box<Str>) throws(Panic) -> RustString {
            RustString.placedIntoString(value)
        }
    }
}

extension BoxOfText {
    /// `From<&str>` and `From<&mut str>` of `Box<str>`: a box of a copy of its own.
    public enum Placed: FromWitness {
        public typealias Value = Box<Str>
        public typealias Source = Read.Value

        public static func from(_ value: Read.Value) throws(Panic) -> Box<Str> {
            Box(Read.text(value).ownedCopy)
        }
    }
}

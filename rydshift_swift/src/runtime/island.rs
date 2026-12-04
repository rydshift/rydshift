//! What generated code names of the runtime's island declarations: the members of `Island`,
//! of a codec, a writer and a reader, and the codecs `IslandCodecs` gives.

use rydshift_ir::island::home::Scalar;

/// The label of each support entry `IslandEntries` is made of, and the name the island's support
/// exports it under (`rydshift_ir`'s `shim/entries.rs`). A native island's main thread is the
/// process's, so `end_main_thread` is none of them.
pub(crate) const ENTRY_LABELS: [(&str, &str); 16] = [
    ("outcome", "outcome"),
    ("message", "message"),
    ("messageLength", "message_length"),
    ("locationFile", "location_file"),
    ("locationFileLength", "location_file_length"),
    ("locationLine", "location_line"),
    ("locationColumn", "location_column"),
    ("input", "input"),
    ("output", "output"),
    ("outputLength", "output_length"),
    ("writeOut", "write_out"),
    ("flushOut", "flush_out"),
    ("nameThread", "name_thread"),
    ("errorFormat", "error_format"),
    ("errorSource", "error_source"),
    ("errorRelease", "error_release"),
];

/// A member of `Island`, of an `IslandCodec`, or of an `IslandWriter` or `IslandReader`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum IslandMember {
    /// `Island.call`: a call whose values each cross as themselves.
    Call,
    /// `Island.begin`: the writer of a call's arguments.
    Begin,
    /// `Island.send`: a call whose values cross as bytes.
    Send,
    /// `Island.sendChanging`: one that writes back what it lent to be changed.
    SendChanging,
    /// `Island.release`: the drop of a value that stays in the island.
    Release,
    /// `Island.copy`: the copy of a value of a `Copy` type that stays in the island.
    Copy,
    /// `Island.lendSlice`: a `&[T]` lent as where its elements are, which the island shares.
    LendSlice,
    /// `Island.lendChars`: a `&[char]`, its elements as their scalar values.
    LendChars,
    /// `Island.lendText`: a `&str`, as where its bytes are.
    LendText,
    /// `Island.lendMutSlice`: a `&mut [T]`, which the island changes in place.
    LendMutSlice,
    /// `Island.lendMutChars`: a `&mut [char]`, the same.
    LendMutChars,
    /// `Island.formatter`: the codec of a formatter lent to the island.
    Formatter,
    /// `Island.formatted`: what the island wrote to the formatter it was lent.
    Formatted,
    Encode,
    Decode,
    /// `IslandWriter.variant` and `IslandReader.variant`: the number of an enum's variant.
    Variant,
    /// `IslandReader.finish`: that the answer holds nothing more.
    Finish,
}

impl IslandMember {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            IslandMember::Call => "call",
            IslandMember::Begin => "begin",
            IslandMember::Send => "send",
            IslandMember::SendChanging => "sendChanging",
            IslandMember::Release => "release",
            IslandMember::Copy => "copy",
            IslandMember::LendSlice => "lendSlice",
            IslandMember::LendChars => "lendChars",
            IslandMember::LendText => "lendText",
            IslandMember::LendMutSlice => "lendMutSlice",
            IslandMember::LendMutChars => "lendMutChars",
            IslandMember::Formatter => "formatter",
            IslandMember::Formatted => "formatted",
            IslandMember::Encode => "encode",
            IslandMember::Decode => "decode",
            IslandMember::Variant => "variant",
            IslandMember::Finish => "finish",
        }
    }
}

/// A codec of `IslandCodecs`: a value, or a function of the codecs of the parts.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Codec {
    Scalar(Scalar),
    Unit,
    /// `&str`, the runtime's `Str`.
    Text,
    /// `String`, the runtime's `RustString`.
    String,
    FmtError,
    Vec,
    Slice,
    Array,
    Option,
    Result,
    Box,
    /// A tuple of one field, the runtime's `Tuple1`.
    Tuple1,
    /// A tuple of two fields or more.
    Tuple,
    /// A value that stays in the island, by its address.
    Handle,
    /// A slice of values that stay in the island, by where its elements are and how many.
    HandleElements,
    /// `BTreeMap`, of the codecs of its keys and values and its keys' `Ord`.
    BTreeMap,
    /// `BTreeSet`, of the codec of its elements and their `Ord`.
    BTreeSet,
    /// `&OsStr` or `&Path`, the runtime's vector of its bytes, as its bytes.
    OsBytes,
    /// `Cow`, of the codecs of what it borrows and what it owns.
    Cow,
    /// `io::Error`, of the island's entries, which reach a payload it keeps.
    IoError,
    /// `string::FromUtf8Error`, as its bytes.
    FromUtf8Error,
    /// A reference to an error trait object the island gives back, of its entries.
    ErrorObject,
}

impl Codec {
    /// Its name: a scalar's is its type's as Rust names it.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Codec::Scalar(scalar) => scalar.rust_name(),
            Codec::Unit => "unit",
            Codec::Text => "text",
            Codec::String => "string",
            Codec::FmtError => "fmtError",
            Codec::Vec => "vec",
            Codec::Slice => "slice",
            Codec::Array => "array",
            Codec::Option => "option",
            Codec::Result => "result",
            Codec::Box => "box",
            Codec::Tuple1 => "tuple1",
            Codec::Tuple => "tuple",
            Codec::Handle => "handle",
            Codec::HandleElements => "handleElements",
            Codec::BTreeMap => "btreeMap",
            Codec::BTreeSet => "btreeSet",
            Codec::OsBytes => "osBytes",
            Codec::Cow => "cow",
            Codec::IoError => "ioError",
            Codec::FromUtf8Error => "fromUtf8Error",
            Codec::ErrorObject => "errorObject",
        }
    }
}
